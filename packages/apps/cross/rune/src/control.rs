use std::thread;

use garage_core::{
    Asset, AssetKind, Project, best_host_asset, directly_installable,
    download_asset as core_download_asset, download_dir, filtered_projects, install_project,
    project as catalog_project, uninstall_project as core_uninstall_project,
};

use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetGroup {
    Desktop,
    Mobile,
    Cli,
    EditorExtensions,
    BrowserExtensions,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSection {
    Linux,
    MacOs,
    Windows,
    Android,
    Ios,
    JetBrains,
    VsCode,
    Zed,
    Chrome,
    Firefox,
    BrowserOther,
    Other,
}

impl AssetSection {
    pub fn title(self) -> &'static str {
        match self {
            Self::Linux => "Linux",
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
            Self::Android => "Android",
            Self::Ios => "iOS/iPadOS",
            Self::JetBrains => "JetBrains",
            Self::VsCode => "VS Code",
            Self::Zed => "Zed",
            Self::Chrome => "Chrome (.crx)",
            Self::Firefox => "Firefox (.xpi)",
            Self::BrowserOther => "Other (.zip)",
            Self::Other => "Other",
        }
    }
}

static OS_SECTIONS: [AssetSection; 4] = [
    AssetSection::Linux,
    AssetSection::MacOs,
    AssetSection::Windows,
    AssetSection::Other,
];
static MOBILE_SECTIONS: [AssetSection; 3] = [
    AssetSection::Android,
    AssetSection::Ios,
    AssetSection::Other,
];
static EDITOR_SECTIONS: [AssetSection; 4] = [
    AssetSection::JetBrains,
    AssetSection::VsCode,
    AssetSection::Zed,
    AssetSection::Other,
];
static BROWSER_SECTIONS: [AssetSection; 3] = [
    AssetSection::Chrome,
    AssetSection::Firefox,
    AssetSection::BrowserOther,
];
static OTHER_SECTIONS: [AssetSection; 1] = [AssetSection::Other];

impl AssetGroup {
    pub const ORDER: [Self; 6] = [
        Self::Desktop,
        Self::Mobile,
        Self::Cli,
        Self::EditorExtensions,
        Self::BrowserExtensions,
        Self::Other,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Mobile => "Mobile",
            Self::Cli => "CLI",
            Self::EditorExtensions => "Editor Extensions",
            Self::BrowserExtensions => "Browser Extensions",
            Self::Other => "Other Assets",
        }
    }

    pub fn sections(self) -> &'static [AssetSection] {
        match self {
            Self::Desktop | Self::Cli => &OS_SECTIONS,
            Self::Mobile => &MOBILE_SECTIONS,
            Self::EditorExtensions => &EDITOR_SECTIONS,
            Self::BrowserExtensions => &BROWSER_SECTIONS,
            Self::Other => &OTHER_SECTIONS,
        }
    }
}

fn is_editor_extension(label: &str) -> bool {
    [
        "vscode",
        "jetbrains",
        "zed",
        "cursor",
        "neovim",
        "vim",
        "emacs",
        "sublime",
    ]
    .iter()
    .any(|needle| label.contains(needle))
}

fn is_browser_package(label: &str) -> bool {
    ["safari", "chromium", "chrome", "firefox"]
        .iter()
        .any(|needle| label.contains(needle))
        || label.ends_with(".crx")
        || label.ends_with(".xpi")
}

pub fn asset_group(asset: &Asset) -> AssetGroup {
    let label = asset.label.to_ascii_lowercase();
    match asset.kind {
        AssetKind::Desktop => AssetGroup::Desktop,
        AssetKind::Mobile => AssetGroup::Mobile,
        AssetKind::Cli | AssetKind::Server => AssetGroup::Cli,
        AssetKind::Extension if is_editor_extension(&label) => AssetGroup::EditorExtensions,
        AssetKind::Browser | AssetKind::Extension => AssetGroup::BrowserExtensions,
        AssetKind::Model | AssetKind::Other if is_browser_package(&label) => {
            AssetGroup::BrowserExtensions
        }
        AssetKind::Model | AssetKind::Other => AssetGroup::Other,
    }
}

fn operating_system_section(label: &str) -> AssetSection {
    if label.contains("linux")
        || label.ends_with(".appimage")
        || label.ends_with(".deb")
        || label.ends_with(".rpm")
    {
        AssetSection::Linux
    } else if label.contains("windows")
        || label.contains("msvc")
        || label.ends_with(".exe")
        || label.ends_with(".msi")
    {
        AssetSection::Windows
    } else if label.contains("macos")
        || label.contains("darwin")
        || label.ends_with(".dmg")
        || label.ends_with(".app.zip")
    {
        AssetSection::MacOs
    } else {
        AssetSection::Other
    }
}

fn mobile_section(label: &str) -> AssetSection {
    if label.contains("android") || label.ends_with(".apk") || label.ends_with(".aab") {
        AssetSection::Android
    } else if label.contains("ios")
        || label.contains("ipad")
        || label.ends_with(".ipa")
        || label.ends_with(".xcarchive.zip")
        || label.ends_with(".app.zip")
    {
        AssetSection::Ios
    } else {
        AssetSection::Other
    }
}

fn editor_section(label: &str) -> AssetSection {
    if label.contains("jetbrains") {
        AssetSection::JetBrains
    } else if label.contains("vscode") || label.contains("vs-code") {
        AssetSection::VsCode
    } else if label.contains("zed") {
        AssetSection::Zed
    } else {
        AssetSection::Other
    }
}

fn browser_section(label: &str) -> AssetSection {
    if label.ends_with(".crx") {
        AssetSection::Chrome
    } else if label.ends_with(".xpi") {
        AssetSection::Firefox
    } else {
        AssetSection::BrowserOther
    }
}

pub fn asset_section(asset: &Asset) -> AssetSection {
    let label = asset.label.to_ascii_lowercase();
    match asset_group(asset) {
        AssetGroup::Desktop | AssetGroup::Cli => operating_system_section(&label),
        AssetGroup::Mobile => mobile_section(&label),
        AssetGroup::EditorExtensions => editor_section(&label),
        AssetGroup::BrowserExtensions => browser_section(&label),
        AssetGroup::Other => AssetSection::Other,
    }
}

pub fn assets_in_group(project: &Project, group: AssetGroup) -> Vec<&Asset> {
    project
        .assets
        .iter()
        .filter(|asset| asset_group(asset) == group)
        .collect()
}

fn project_order(left: &Project, right: &Project) -> std::cmp::Ordering {
    left.title
        .to_lowercase()
        .cmp(&right.title.to_lowercase())
        .then_with(|| left.slug.cmp(&right.slug))
}

pub fn recommended_assets(project: &Project) -> Vec<&Asset> {
    [AssetKind::Desktop, AssetKind::Cli, AssetKind::Server]
        .into_iter()
        .filter_map(|kind| {
            best_host_asset(
                project
                    .assets_of_kind(kind)
                    .into_iter()
                    .filter(|asset| directly_installable(asset)),
            )
        })
        .collect()
}

pub fn best_installable_asset(project: &Project) -> Option<&Asset> {
    recommended_assets(project).into_iter().next()
}

/// Projects matching the current query and kind filter.
pub fn visible_projects(s: &State) -> Vec<&'static Project> {
    let query = s.query.text.trim();
    let needle = if query.is_empty() { None } else { Some(query) };
    let mut projects = filtered_projects(needle, s.kind.kind()).unwrap_or_default();
    if s.hide_empty {
        projects.retain(|project| project.assets.iter().any(|asset| !asset.url.is_empty()));
    }
    projects.sort_by(|left, right| project_order(left, right));
    projects
}

pub fn cycle_kind(s: &mut State) {
    s.kind = s.kind.cycle();
    keep_selection_visible(s);
}

pub fn toggle_hide_empty(s: &mut State) {
    s.hide_empty = !s.hide_empty;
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
        s.refresh_installations();
    }
}

pub fn on_query_edit(s: &mut State) {
    keep_selection_visible(s);
}

pub fn select(s: &mut State, slug: &str) {
    s.selected = Some(slug.to_string());
    s.notice.clear();
    s.error.clear();
    s.refresh_installations();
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
    s.refresh_installations();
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

pub fn operation_busy(s: &State) -> bool {
    s.downloading || s.installing || s.uninstalling
}

/// Install the best asset of the selected project for this host.
pub fn install_selected(s: &mut State) {
    install_asset(s, None);
}

fn finish_download(s: &mut State, outcome: garage_core::Result<std::path::PathBuf>) {
    s.downloading = false;
    match outcome {
        Ok(path) => {
            s.notice = format!("downloaded to {}", path.display());
            s.error.clear();
        }
        Err(error) => {
            s.error = error.to_string();
            s.notice.clear();
        }
    }
    s.refresh_installations();
}

fn finish_install(s: &mut State, outcome: garage_core::Result<garage_core::InstallOutcome>) {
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
    s.refresh_installations();
}

fn finish_uninstall(s: &mut State, outcome: garage_core::Result<garage_core::Installation>) {
    s.uninstalling = false;
    match outcome {
        Ok(installation) => {
            s.notice = installation.uninstalled_message();
            s.error.clear();
        }
        Err(error) => {
            s.error = error.to_string();
            s.notice.clear();
        }
    }
    s.refresh_installations();
}

fn install_project_asset(s: &mut State, slug: &str, label: Option<&str>) {
    if operation_busy(s) {
        return;
    }
    let Ok(project) = catalog_project(slug) else {
        s.error = format!("unknown app `{slug}`");
        return;
    };
    let title = project.title.clone();
    let slug = project.slug.clone();
    s.installing = true;
    s.error.clear();
    s.notice = format!("Installing {}…", title);
    let label = label.map(str::to_string);
    let Some(handle) = s.handle.clone() else {
        let outcome = catalog_project(&slug)
            .and_then(|project| install_project(project, None, label.as_deref(), false));
        finish_install(s, outcome);
        return;
    };
    thread::spawn(move || {
        let outcome = catalog_project(&slug)
            .and_then(|project| install_project(project, None, label.as_deref(), false));
        handle.update_if(move |s, _| {
            finish_install(s, outcome);
            true
        });
    });
}

fn download_named_asset(slug: &str, label: &str) -> garage_core::Result<std::path::PathBuf> {
    let project = catalog_project(slug)?;
    let asset = project
        .assets
        .iter()
        .find(|asset| asset.label == label)
        .ok_or_else(|| garage_core::GarageError::NotFound(format!("asset `{label}`")))?;
    core_download_asset(asset, &download_dir(), |_, _| {})
}

fn download_project_asset(s: &mut State, slug: &str, label: &str) {
    if operation_busy(s) {
        return;
    }
    let Ok(project) = catalog_project(slug) else {
        s.error = format!("unknown app `{slug}`");
        return;
    };
    if !project.assets.iter().any(|asset| asset.label == label) {
        s.error = format!("asset `{label}` not found");
        return;
    }
    s.downloading = true;
    s.error.clear();
    s.notice = format!("Downloading {label}…");
    let slug = project.slug.clone();
    let label = label.to_string();
    let Some(handle) = s.handle.clone() else {
        let outcome = download_named_asset(&slug, &label);
        finish_download(s, outcome);
        return;
    };
    thread::spawn(move || {
        let outcome = download_named_asset(&slug, &label);
        handle.update_if(move |s, _| {
            finish_download(s, outcome);
            true
        });
    });
}

fn uninstall_project_asset(s: &mut State, slug: &str, label: Option<&str>) {
    if operation_busy(s) {
        return;
    }
    let Ok(project) = catalog_project(slug) else {
        s.error = format!("unknown app `{slug}`");
        return;
    };
    let title = project.title.clone();
    let slug = project.slug.clone();
    s.uninstalling = true;
    s.error.clear();
    s.notice = format!("Uninstalling {}…", title);
    let label = label.map(str::to_string);
    let Some(handle) = s.handle.clone() else {
        let outcome = catalog_project(&slug)
            .and_then(|project| core_uninstall_project(project, None, label.as_deref()));
        finish_uninstall(s, outcome);
        return;
    };
    thread::spawn(move || {
        let outcome = catalog_project(&slug)
            .and_then(|project| core_uninstall_project(project, None, label.as_deref()));
        handle.update_if(move |s, _| {
            finish_uninstall(s, outcome);
            true
        });
    });
}

/// Download one specific asset of the selected project without installing it.
pub fn download_asset(s: &mut State, label: &str) {
    let Some(project) = s.selected_project() else {
        s.error = "select an app first".into();
        return;
    };
    let slug = project.slug.clone();
    download_project_asset(s, &slug, label);
}

/// Uninstall the best detected installation of the selected project.
pub fn uninstall_selected(s: &mut State) {
    uninstall_asset(s, None);
}

/// Install one specific asset of the selected project by label. Real app
/// launches dispatch the download/install to a worker thread; handle-less
/// headless states use the same code path synchronously.
pub fn install_asset(s: &mut State, label: Option<&str>) {
    let Some(project) = s.selected_project() else {
        s.error = "select an app first".into();
        return;
    };
    let slug = project.slug.clone();
    install_project_asset(s, &slug, label);
}

/// Uninstall one specific detected asset of the selected project by label.
pub fn uninstall_asset(s: &mut State, label: Option<&str>) {
    let Some(project) = s.selected_project() else {
        s.error = "select an app first".into();
        return;
    };
    let slug = project.slug.clone();
    uninstall_project_asset(s, &slug, label);
}

/// Whether one asset can be installed unattended on this machine right now.
pub fn install_ready(s: &State, asset: &Asset) -> bool {
    if !directly_installable(asset) {
        return false;
    }
    asset.kind != AssetKind::Mobile
        || garage_core::asset_mobile_platform(asset)
            .is_some_and(|platform| s.mobile_platforms.contains(&platform))
}

/// Whether the project offers any asset installable on this machine right now.
pub fn installable_now(s: &State, project: &Project) -> bool {
    project.assets.iter().any(|asset| install_ready(s, asset))
}

/// Whether the project offers any asset installable on this host.
pub fn installable(project: &Project) -> bool {
    project.assets.iter().any(directly_installable)
}

pub fn kind_badge(kind: AssetKind) -> &'static str {
    kind.label()
}
