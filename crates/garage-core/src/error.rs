use std::io;

#[derive(Debug, thiserror::Error)]
pub enum GarageError {
    #[error("catalog error: {0}")]
    Catalog(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("no compatible asset: {0}")]
    NoAsset(String),
    #[error("download verification failed for {label}: expected {expected} bytes, got {actual}")]
    SizeMismatch {
        label: String,
        expected: u64,
        actual: u64,
    },
    #[error("unsupported install action: {0}")]
    Unsupported(String),
    #[error("mobile device error: {0}")]
    Device(String),
    #[error("command failed: {0}")]
    Command(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] ureq::Error),
}

pub type Result<T> = std::result::Result<T, GarageError>;
