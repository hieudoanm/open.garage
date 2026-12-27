pub mod catalog;
pub mod device;
pub mod download;
pub mod error;
pub mod install;
mod installation;
pub mod model;
pub mod platform;

pub use catalog::{catalog, filtered_projects, project};
pub use device::{MobileDevice, MobilePlatform, connected_devices};
pub use download::{download_asset, download_dir};
pub use error::{GarageError, Result};
pub use install::{
    InstallOutcome, InstallPlan, directly_installable, install_asset, install_project,
    plan_install, uninstall_project,
};
pub use installation::{Installation, asset_mobile_platform, installed_asset, uninstall_asset};
pub use model::{Asset, AssetKind, Catalog, Project};
pub use platform::{best_host_asset, compatible_host, host_summary};
