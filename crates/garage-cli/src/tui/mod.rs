use std::collections::HashSet;
use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use garage_core::{
    Asset, Project, catalog, directly_installable, download_asset, download_dir, install_asset,
    install_project, installed_asset, uninstall_asset,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table, Wrap};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Apps,
    Assets,
}

enum Mode {
    Normal,
    Search,
}

enum Job {
    Download(Asset),
    Install(Asset),
    AutoInstall(String),
    Uninstall(Asset),
}

enum Message {
    Progress(String),
    Done(Result<String, String>),
}

struct App {
    projects: Vec<&'static Project>,
    focus: Focus,
    mode: Mode,
    app_cursor: usize,
    asset_cursor: usize,
    filter: String,
    input: String,
    status: String,
    busy: Option<String>,
    installations: HashSet<String>,
    mobile_platforms: Vec<garage_core::MobilePlatform>,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        let projects = catalog()
            .map(|catalog| catalog.projects.iter().collect())
            .unwrap_or_default();
        let mut app = Self {
            projects,
            focus: Focus::Apps,
            mode: Mode::Normal,
            app_cursor: 0,
            asset_cursor: 0,
            filter: String::new(),
            input: String::new(),
            status:
                "ready — / filter, Tab pane, d download, i install, u uninstall, a auto-install"
                    .into(),
            busy: None,
            installations: HashSet::new(),
            mobile_platforms: Vec::new(),
            should_quit: false,
        };
        app.refresh_installations();
        app
    }

    fn refresh_installations(&mut self) {
        self.installations.clear();
        let Some(project) = self.selected_project() else {
            return;
        };
        self.mobile_platforms.clear();
        if project
            .assets
            .iter()
            .any(|asset| asset.kind == garage_core::AssetKind::Mobile)
        {
            self.mobile_platforms = garage_core::connected_devices()
                .into_iter()
                .map(|device| device.platform)
                .collect();
        }
        for asset in project
            .assets
            .iter()
            .filter(|asset| asset.kind.installable())
        {
            if asset.kind == garage_core::AssetKind::Mobile
                && garage_core::asset_mobile_platform(asset)
                    .is_none_or(|platform| !self.mobile_platforms.contains(&platform))
            {
                continue;
            }
            if installed_asset(asset).is_some() {
                self.installations.insert(asset.label.clone());
            }
        }
    }

    fn visible_projects(&self) -> Vec<&'static Project> {
        let needle = self.filter.to_lowercase();
        self.projects
            .iter()
            .copied()
            .filter(|project| {
                needle.is_empty()
                    || project.slug.to_lowercase().contains(&needle)
                    || project.title.to_lowercase().contains(&needle)
                    || project.description.to_lowercase().contains(&needle)
                    || project.section.to_lowercase().contains(&needle)
            })
            .collect()
    }

    fn selected_project(&self) -> Option<&'static Project> {
        self.visible_projects().get(self.app_cursor).copied()
    }

    fn selected_asset(&self) -> Option<&'static Asset> {
        self.selected_project()?.assets.get(self.asset_cursor)
    }

    fn clamp(&mut self) {
        let apps = self.visible_projects().len();
        if apps == 0 {
            self.app_cursor = 0;
        } else {
            self.app_cursor = self.app_cursor.min(apps - 1);
        }
        let assets = self
            .selected_project()
            .map_or(0, |project| project.assets.len());
        if assets == 0 {
            self.asset_cursor = 0;
        } else {
            self.asset_cursor = self.asset_cursor.min(assets - 1);
        }
    }

    fn install_ready(&self, asset: &Asset) -> bool {
        if !directly_installable(asset) {
            return false;
        }
        asset.kind != garage_core::AssetKind::Mobile
            || garage_core::asset_mobile_platform(asset)
                .is_some_and(|platform| self.mobile_platforms.contains(&platform))
    }

    fn move_down(&mut self) {
        match self.focus {
            Focus::Apps => {
                if self.app_cursor + 1 < self.visible_projects().len() {
                    self.app_cursor += 1;
                    self.asset_cursor = 0;
                    self.refresh_installations();
                }
            }
            Focus::Assets => {
                if let Some(project) = self.selected_project()
                    && self.asset_cursor + 1 < project.assets.len()
                {
                    self.asset_cursor += 1;
                }
            }
        }
    }

    fn move_up(&mut self) {
        match self.focus {
            Focus::Apps => {
                self.app_cursor = self.app_cursor.saturating_sub(1);
                self.asset_cursor = 0;
                self.refresh_installations();
            }
            Focus::Assets => self.asset_cursor = self.asset_cursor.saturating_sub(1),
        }
    }
}

struct TerminalGuard;
impl TerminalGuard {
    fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

pub fn run() -> io::Result<()> {
    let mut app = App::new();
    let (tx, rx) = mpsc::channel::<Message>();
    let _guard = TerminalGuard::new()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    while !app.should_quit {
        terminal.draw(|frame| draw(frame, &app))?;
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            handle_key(&mut app, key.code, &tx);
        }
        while let Ok(message) = rx.try_recv() {
            match message {
                Message::Progress(progress) => app.status = progress,
                Message::Done(result) => {
                    app.busy = None;
                    app.status = match result {
                        Ok(message) => message,
                        Err(error) => format!("error: {error}"),
                    };
                    app.refresh_installations();
                }
            }
        }
    }
    terminal.show_cursor()?;
    Ok(())
}

fn spawn_job(app: &mut App, job: Job, tx: &mpsc::Sender<Message>) {
    if app.busy.is_some() {
        app.status = "another operation is already running".into();
        return;
    }
    let label = match &job {
        Job::Download(asset) => format!("downloading {}", asset.label),
        Job::Install(asset) => format!("installing {}", asset.label),
        Job::AutoInstall(slug) => format!("auto-installing {slug}"),
        Job::Uninstall(asset) => format!("uninstalling {}", asset.label),
    };
    app.busy = Some(label.clone());
    app.status = format!("{label}…");
    let tx = tx.clone();
    let _ = thread::Builder::new().name(label.clone()).spawn(move || {
        let result = match job {
            Job::Download(asset) => {
                let progress_tx = tx.clone();
                let label = asset.label.clone();
                download_asset(&asset, &download_dir(), move |done, total| {
                    let _ = progress_tx
                        .send(Message::Progress(format!("{label}: {done}/{total} bytes")));
                })
                .map(|path| format!("downloaded {}", path.display()))
                .map_err(|error| error.to_string())
            }
            Job::Install(asset) => {
                let progress_tx = tx.clone();
                let label = asset.label.clone();
                install_asset(&asset, false, move |done, total| {
                    let _ = progress_tx
                        .send(Message::Progress(format!("{label}: {done}/{total} bytes")));
                })
                .map(|outcome| outcome.message())
                .map_err(|error| error.to_string())
            }
            Job::AutoInstall(slug) => garage_core::project(&slug)
                .and_then(|project| install_project(project, None, None, false))
                .map(|outcome| outcome.message())
                .map_err(|error| error.to_string()),
            Job::Uninstall(asset) => uninstall_asset(&asset)
                .map(|installation| installation.uninstalled_message())
                .map_err(|error| error.to_string()),
        };
        let _ = tx.send(Message::Done(result));
    });
}

fn handle_key(app: &mut App, code: KeyCode, tx: &mpsc::Sender<Message>) {
    match app.mode {
        Mode::Search => return handle_search_key(app, code),
        Mode::Normal => {}
    }
    match code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Tab | KeyCode::BackTab => {
            app.focus = if app.focus == Focus::Apps {
                Focus::Assets
            } else {
                Focus::Apps
            };
        }
        KeyCode::Enter => app.focus = Focus::Assets,
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Char('/') => {
            app.input = app.filter.clone();
            app.mode = Mode::Search;
        }
        KeyCode::Char('d') => {
            if let Some(asset) = app.selected_asset().cloned() {
                spawn_job(app, Job::Download(asset), tx);
            }
        }
        KeyCode::Char('i') => {
            if let Some(asset) = app.selected_asset().cloned() {
                if app.install_ready(&asset) {
                    spawn_job(app, Job::Install(asset), tx);
                } else if !garage_core::compatible_host(&asset) {
                    app.status = format!(
                        "{} targets another host — press d to download it",
                        asset.label
                    );
                } else if asset.kind == garage_core::AssetKind::Mobile
                    && directly_installable(&asset)
                {
                    app.status = format!(
                        "connect a matching mobile device to install {} — press d to download it",
                        asset.label
                    );
                } else {
                    app.status =
                        format!("{} is download-only — press d to download it", asset.label);
                }
            }
        }
        KeyCode::Char('u') => {
            if let Some(asset) = app.selected_asset().cloned() {
                if installed_asset(&asset).is_some() {
                    spawn_job(app, Job::Uninstall(asset), tx);
                } else {
                    app.status = format!("no installed target detected for {}", asset.label);
                }
            }
        }
        KeyCode::Char('a') => {
            if let Some(project) = app.selected_project() {
                spawn_job(app, Job::AutoInstall(project.slug.clone()), tx);
            }
        }
        _ => {}
    }
}

fn handle_search_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            app.input.clear();
            app.filter.clear();
            app.mode = Mode::Normal;
            app.clamp();
            app.refresh_installations();
        }
        KeyCode::Enter => app.mode = Mode::Normal,
        KeyCode::Backspace => {
            app.input.pop();
            app.filter = app.input.clone();
            app.app_cursor = 0;
            app.asset_cursor = 0;
            app.refresh_installations();
        }
        KeyCode::Char(ch) => {
            app.input.push(ch);
            app.filter = app.input.clone();
            app.app_cursor = 0;
            app.asset_cursor = 0;
            app.refresh_installations();
        }
        _ => {}
    }
}

fn selection(active: bool) -> Style {
    if active {
        Style::default()
            .bg(Color::Cyan)
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().bg(Color::DarkGray)
    }
}

fn draw(frame: &mut ratatui::Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(frame.area());
    draw_header(frame, chunks[0], app);
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(chunks[1]);
    draw_apps(frame, body[0], app);
    draw_detail(frame, body[1], app);
    draw_footer(frame, chunks[2], app);
}

fn draw_header(frame: &mut ratatui::Frame, area: Rect, app: &App) {
    let filter = if app.filter.is_empty() {
        String::new()
    } else {
        format!("  filter: {}", app.filter)
    };
    let busy = app
        .busy
        .as_deref()
        .map(|job| format!("  {job}"))
        .unwrap_or_default();
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("open garage", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(" tui", Style::default().fg(Color::Cyan)),
            Span::styled(filter, Style::default().fg(Color::Yellow)),
            Span::styled(busy, Style::default().fg(Color::Magenta)),
        ])),
        area,
    );
}

fn draw_apps(frame: &mut ratatui::Frame, area: Rect, app: &App) {
    let visible = app.visible_projects();
    let rows = visible.iter().enumerate().map(|(index, project)| {
        let style = if index == app.app_cursor {
            selection(app.focus == Focus::Apps)
        } else {
            Style::default()
        };
        Row::new(vec![
            project.slug.clone(),
            project.section.clone(),
            project.assets.len().to_string(),
        ])
        .style(style)
    });
    let table = Table::new(
        rows,
        [
            Constraint::Min(20),
            Constraint::Length(14),
            Constraint::Length(5),
        ],
    )
    .header(
        Row::new(vec!["project", "section", "assets"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::default().borders(Borders::ALL).title("Apps"));
    frame.render_widget(table, area);
}

fn draw_detail(frame: &mut ratatui::Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(1)])
        .split(area);
    let lines = if let Some(project) = app.selected_project() {
        vec![
            Line::from(vec![Span::styled(
                project.title.clone(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(format!("slug: {}", project.slug)),
            Line::from(format!("section: {}", project.section)),
            Line::from(format!("repo: {}", project.repo)),
            Line::from(format!("url: {}", project.url)),
            Line::from(project.description.clone()),
        ]
    } else {
        vec![Line::from("no projects match")]
    };
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::default().borders(Borders::ALL).title("Detail")),
        chunks[0],
    );
    draw_assets(frame, chunks[1], app);
}

fn draw_assets(frame: &mut ratatui::Frame, area: Rect, app: &App) {
    let rows = app
        .selected_project()
        .map(|project| {
            project
                .assets
                .iter()
                .enumerate()
                .map(|(index, asset)| {
                    let style = if index == app.asset_cursor {
                        selection(app.focus == Focus::Assets)
                    } else {
                        Style::default()
                    };
                    let action = if app.installations.contains(&asset.label) {
                        "installed"
                    } else if app.install_ready(asset) {
                        "install"
                    } else {
                        "download"
                    };
                    Row::new(vec![
                        asset.kind.label().to_string(),
                        action.into(),
                        asset.size.to_string(),
                        asset.label.clone(),
                    ])
                    .style(style)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(9),
            Constraint::Length(12),
            Constraint::Min(20),
        ],
    )
    .header(
        Row::new(vec!["kind", "action", "bytes", "asset"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Release assets"),
    );
    frame.render_widget(table, area);
}

fn draw_footer(frame: &mut ratatui::Frame, area: Rect, app: &App) {
    let mode = match app.mode {
        Mode::Normal => "normal",
        Mode::Search => "search",
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(format!(
                "mode: {mode}  focus: {}",
                if app.focus == Focus::Apps {
                    "apps"
                } else {
                    "assets"
                }
            )),
            Line::from(app.status.clone()),
        ])
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("Status")),
        area,
    );
}
