use garage_core::{AssetKind, Project};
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
    /// True while an install is running — buttons stay disabled.
    pub installing: bool,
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
            installing: false,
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
                    .find(|project| {
                        project.assets.iter().any(|asset| {
                            asset.kind.installable() && garage_core::compatible_host(asset)
                        })
                    })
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
        state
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
