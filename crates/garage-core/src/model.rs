use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub source: String,
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub url: String,
    pub repo: String,
    pub section: String,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub app: String,
    pub platform: String,
    pub label: String,
    pub size: u64,
    pub url: String,
    pub kind: AssetKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    Cli,
    Server,
    Desktop,
    Mobile,
    Browser,
    Extension,
    Model,
    Other,
}

impl AssetKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "cli" => Some(Self::Cli),
            "server" => Some(Self::Server),
            "desktop" => Some(Self::Desktop),
            "mobile" => Some(Self::Mobile),
            "browser" => Some(Self::Browser),
            "extension" | "extensions" => Some(Self::Extension),
            "model" => Some(Self::Model),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Server => "server",
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
            Self::Browser => "browser",
            Self::Extension => "extension",
            Self::Model => "model",
            Self::Other => "other",
        }
    }

    pub fn installable(self) -> bool {
        matches!(
            self,
            Self::Cli | Self::Server | Self::Desktop | Self::Mobile
        )
    }
}

impl Project {
    pub fn assets_of_kind(&self, kind: AssetKind) -> Vec<&Asset> {
        self.assets
            .iter()
            .filter(|asset| asset.kind == kind)
            .collect()
    }
}
