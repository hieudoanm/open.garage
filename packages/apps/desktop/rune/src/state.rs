use std::collections::HashMap;

use garage_core::{AssetKind, Installation, MobilePlatform, Project};
use rune::{AppHandle, TextEdit};

/// Which asset family the catalog list is filtered to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindFilter {
    All,
    Desktop,
    Cli,
    Mobile,
}

impl KindFilter {
    pub fn cycle(self) -> Self {
        match self {
            Self::All => Self::Desktop,
            Self::Desktop => Self::Cli,
            Self::Cli => Self::Mobile,
            Self::Mobile => Self::All,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All apps",
            Self::Desktop => "Desktop",
            Self::Cli => "CLI",
            Self::Mobile => "Mobile",
        }
    }

    pub fn kind(self) -> Option<AssetKind> {
        match self {
            Self::All => None,
            Self::Desktop => Some(AssetKind::Desktop),
            Self::Cli => Some(AssetKind::Cli),
            Self::Mobile => Some(AssetKind::Mobile),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

pub struct State {
    pub handle: Option<AppHandle<State>>,
    pub query: TextEdit,
    pub kind: KindFilter,
    pub hide_empty: bool,
    /// Slug of the project shown in the detail pane.
    pub selected: Option<String>,
    /// True while a download is running — buttons stay disabled.
    pub downloading: bool,
    /// True while an install is running — buttons stay disabled.
    pub installing: bool,
    /// True while an uninstall is running — buttons stay disabled.
    pub uninstalling: bool,
    /// Mobile platforms with a currently connected device.
    pub mobile_platforms: Vec<MobilePlatform>,
    /// Detected installations for assets of the selected project, keyed by asset label.
    pub installations: HashMap<String, Installation>,
    pub notice: String,
    pub error: String,
    pub theme: ThemeMode,
    /// Detected host platform shown beside assets and used by core asset matching.
    pub host: String,
}

impl State {
    pub fn new() -> Self {
        let mut state = Self {
            handle: None,
            query: TextEdit::default(),
            kind: KindFilter::All,
            hide_empty: false,
            selected: None,
            downloading: false,
            installing: false,
            uninstalling: false,
            mobile_platforms: Vec::new(),
            installations: HashMap::new(),
            notice: String::new(),
            error: String::new(),
            theme: ThemeMode::from_env(),
            host: garage_core::host_summary(),
        };
        match garage_core::catalog() {
            Ok(catalog) => {
                state.selected = catalog
                    .projects
                    .iter()
                    .find(|project| project.assets.iter().any(garage_core::directly_installable))
                    .or_else(|| {
                        catalog
                            .projects
                            .iter()
                            .find(|project| !project.assets.is_empty())
                    })
                    .or(catalog.projects.first())
                    .map(|project| project.slug.clone());
                state.notice = format!("{} apps in the garage", catalog.projects.len());
            }
            Err(error) => {
                state.error = format!("catalog unavailable: {error}");
            }
        }
        state.refresh_installations();
        state
    }

    pub fn refresh_installations(&mut self) {
        self.installations.clear();
        let Some(project) = self.selected_project() else {
            return;
        };
        self.mobile_platforms.clear();
        if project
            .assets
            .iter()
            .any(|asset| asset.kind == AssetKind::Mobile)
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
            if asset.kind == AssetKind::Mobile
                && garage_core::asset_mobile_platform(asset)
                    .is_none_or(|platform| !self.mobile_platforms.contains(&platform))
            {
                continue;
            }
            if let Some(installation) = garage_core::installed_asset(asset) {
                self.installations.insert(asset.label.clone(), installation);
            }
        }
    }

    pub fn with_handle(mut self, handle: AppHandle<State>) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn selected_project(&self) -> Option<&'static Project> {
        self.selected
            .as_deref()
            .and_then(|slug| garage_core::project(slug).ok())
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}
