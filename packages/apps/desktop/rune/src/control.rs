use garage_core::{AssetKind, Project, filtered_projects, install_project};

use crate::state::State;

/// Projects matching the current query and kind filter.
pub fn visible_projects(s: &State) -> Vec<&'static Project> {
    let query = s.query.text.trim();
    let needle = if query.is_empty() { None } else { Some(query) };
    filtered_projects(needle, s.kind.kind()).unwrap_or_default()
}

pub fn cycle_kind(s: &mut State) {
    s.kind = s.kind.cycle();
    keep_selection_visible(s);
}

/// When the selection falls outside the filtered list, move it to the first
/// visible project so the detail pane never shows a hidden app.
pub fn keep_selection_visible(s: &mut State) {
    let visible = visible_projects(s);
    let current_visible = s
        .selected
        .as_deref()
        .is_some_and(|slug| visible.iter().any(|p| p.slug == slug));
    if !current_visible {
        s.selected = visible.first().map(|p| p.slug.clone());
    }
}

pub fn on_query_edit(s: &mut State) {
    keep_selection_visible(s);
}

pub fn select(s: &mut State, slug: &str) {
    s.selected = Some(slug.to_string());
    s.notice.clear();
    s.error.clear();
}

pub fn select_next(s: &mut State) {
    step_selection(s, 1);
}

pub fn select_previous(s: &mut State) {
    step_selection(s, -1);
}

fn step_selection(s: &mut State, delta: isize) {
    let visible = visible_projects(s);
    if visible.is_empty() {
        return;
    }
    let current = s
        .selected
        .as_deref()
        .and_then(|slug| visible.iter().position(|p| p.slug == slug))
        .unwrap_or(0) as isize;
    let len = visible.len() as isize;
    let next = (current + delta).rem_euclid(len);
    s.selected = Some(visible[next as usize].slug.clone());
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 || value >= 10.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Install the best asset of the selected project for this host. Runs
/// synchronously — large downloads block the UI thread for now.
pub fn install_selected(s: &mut State) {
    install_asset(s, None);
}

/// Install one specific asset of the selected project by label.
pub fn install_asset(s: &mut State, label: Option<&str>) {
    if s.installing {
        return;
    }
    let Some(project) = s.selected_project() else {
        s.error = "select an app first".into();
        return;
    };
    s.installing = true;
    s.error.clear();
    s.notice = format!("Installing {}…", project.title);
    let outcome = install_project(project, None, label, false);
    s.installing = false;
    match outcome {
        Ok(outcome) => {
            s.notice = outcome.message();
            s.error.clear();
        }
        Err(error) => {
            s.error = error.to_string();
            s.notice.clear();
        }
    }
}

/// Whether the project offers any asset installable on this host.
pub fn installable(project: &Project) -> bool {
    project
        .assets
        .iter()
        .any(|asset| asset.kind.installable() && !asset.url.is_empty())
}

pub fn kind_badge(kind: AssetKind) -> &'static str {
    kind.label()
}
