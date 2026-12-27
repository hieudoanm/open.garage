use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::device::{MobilePlatform, android_devices, connected_devices, ios_devices};
use crate::download::{download_asset, download_dir};
use crate::error::{GarageError, Result};
use crate::installation::{
    Installation, android_package_id, android_packages, applications_dir, asset_mobile_platform,
    bin_dir, executable_name, ios_bundle_id, record_installation,
};
use crate::model::{Asset, AssetKind, Project};
use crate::platform::{best_host_asset, compatible_host};

#[derive(Debug, Clone)]
pub struct InstallPlan<'a> {
    pub project: &'a Project,
    pub asset: &'a Asset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallOutcome {
    Cli {
        binary: PathBuf,
    },
    Desktop {
        app: PathBuf,
    },
    Mobile {
        platform: MobilePlatform,
        device: String,
    },
    DownloadOnly {
        path: PathBuf,
        reason: String,
    },
}

impl InstallOutcome {
    pub fn message(&self) -> String {
        match self {
            Self::Cli { binary } => format!("installed CLI binary at {}", binary.display()),
            Self::Desktop { app } => format!("installed desktop app at {}", app.display()),
            Self::Mobile { platform, device } => {
                format!("installed {} app on {}", platform.label(), device)
            }
            Self::DownloadOnly { path, reason } => {
                format!("downloaded to {} ({reason})", path.display())
            }
        }
    }
}

pub fn plan_install<'a>(
    project: &'a Project,
    kind: Option<AssetKind>,
    asset_label: Option<&str>,
) -> Result<InstallPlan<'a>> {
    if let Some(label) = asset_label {
        let asset = project
            .assets
            .iter()
            .find(|asset| asset.label == label)
            .ok_or_else(|| {
                GarageError::NotFound(format!("asset `{label}` for {}", project.slug))
            })?;
        return Ok(InstallPlan { project, asset });
    }

    let kinds: Vec<AssetKind> = match kind {
        Some(kind) => vec![kind],
        None => {
            let mut kinds = vec![AssetKind::Desktop, AssetKind::Cli, AssetKind::Server];
            if !android_devices().is_empty() || !ios_devices().is_empty() {
                kinds.push(AssetKind::Mobile);
            }
            kinds
        }
    };
    for kind in kinds {
        if kind == AssetKind::Mobile {
            if let Some(asset) = best_mobile_asset(&project.assets)? {
                return Ok(InstallPlan { project, asset });
            }
            continue;
        }
        if let Some(asset) = best_host_asset(project.assets_of_kind(kind)) {
            return Ok(InstallPlan { project, asset });
        }
    }
    let wanted = kind.map_or("auto".to_string(), |kind| kind.label().to_string());
    Err(GarageError::NoAsset(format!("{} ({wanted})", project.slug)))
}

fn best_mobile_asset(assets: &[Asset]) -> Result<Option<&Asset>> {
    let devices = connected_devices();
    if devices.is_empty() {
        return Err(GarageError::Device(
            "no mobile phone connected; connect an Android device with adb or an iOS device available to devicectl".into(),
        ));
    }
    for device in devices {
        let matching = assets
            .iter()
            .filter(|asset| asset.kind == AssetKind::Mobile)
            .filter(|asset| asset_mobile_platform(asset) == Some(device.platform));
        if let Some(asset) = best_host_asset(matching) {
            return Ok(Some(asset));
        }
    }
    Ok(None)
}

pub fn install_project(
    project: &Project,
    kind: Option<AssetKind>,
    asset_label: Option<&str>,
    overwrite: bool,
) -> Result<InstallOutcome> {
    let plan = plan_install(project, kind, asset_label)?;
    install_asset(plan.asset, overwrite, |_, _| {})
}

pub fn uninstall_project(
    project: &Project,
    kind: Option<AssetKind>,
    asset_label: Option<&str>,
) -> Result<Installation> {
    if asset_label.is_some() {
        let plan = plan_install(project, kind, asset_label)?;
        return crate::installation::uninstall_asset(plan.asset);
    }
    let kinds = kind.map_or_else(
        || {
            vec![
                AssetKind::Desktop,
                AssetKind::Cli,
                AssetKind::Server,
                AssetKind::Mobile,
            ]
        },
        |kind| vec![kind],
    );
    for kind in kinds {
        for asset in project.assets_of_kind(kind) {
            if compatible_host(asset) && crate::installation::installed_asset(asset).is_some() {
                return crate::installation::uninstall_asset(asset);
            }
        }
    }
    Err(GarageError::NotFound(format!(
        "installed target for {}",
        project.slug
    )))
}

fn installation_for_outcome(
    outcome: &InstallOutcome,
    mobile_package: Option<String>,
) -> Option<Installation> {
    match outcome {
        InstallOutcome::Cli { binary } => Some(Installation::Cli {
            binary: binary.clone(),
        }),
        InstallOutcome::Desktop { app } => Some(Installation::Desktop { app: app.clone() }),
        InstallOutcome::Mobile { platform, device } => {
            mobile_package.map(|package| Installation::Mobile {
                platform: *platform,
                device: device.clone(),
                package,
            })
        }
        InstallOutcome::DownloadOnly { .. } => None,
    }
}

pub fn install_asset(
    asset: &Asset,
    overwrite: bool,
    progress: impl FnMut(u64, u64),
) -> Result<InstallOutcome> {
    let path = download_asset(asset, &download_dir(), progress)?;
    let (outcome, mobile_package) = match asset.kind {
        AssetKind::Cli | AssetKind::Server => (install_cli(asset, &path, overwrite)?, None),
        AssetKind::Desktop => (install_desktop(asset, &path, overwrite)?, None),
        AssetKind::Mobile => install_mobile(asset, &path)?,
        _ => (
            InstallOutcome::DownloadOnly {
                path,
                reason: format!("{} assets are not auto-installed", asset.kind.label()),
            },
            None,
        ),
    };
    if let Some(installation) = installation_for_outcome(&outcome, mobile_package) {
        record_installation(asset, &installation);
    }
    Ok(outcome)
}

fn copy_file(source: &Path, destination: &Path, overwrite: bool) -> Result<()> {
    if destination.exists() {
        if !overwrite {
            return Err(GarageError::Unsupported(format!(
                "{} already exists; pass --yes to replace it",
                destination.display()
            )));
        }
        fs::remove_file(destination)?;
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, destination)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(destination)?.permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(destination, permissions)?;
    }
    Ok(())
}

fn install_cli(asset: &Asset, path: &Path, overwrite: bool) -> Result<InstallOutcome> {
    let lower = asset.label.to_lowercase();
    if lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        return Err(GarageError::Unsupported(format!(
            "archived CLI asset {}; download it and inspect the archive manually",
            asset.label
        )));
    }
    let name = executable_name(asset);
    let destination = bin_dir().join(if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name
    });
    copy_file(path, &destination, overwrite)?;
    Ok(InstallOutcome::Cli {
        binary: destination,
    })
}

fn run(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program).args(args).output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(GarageError::Command(format!(
            "{} {}: {}",
            program,
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

fn copy_app_bundle(app: &Path, overwrite: bool) -> Result<PathBuf> {
    let destination = applications_dir()?.join(
        app.file_name()
            .ok_or_else(|| GarageError::Unsupported("invalid app bundle name".into()))?,
    );
    if destination.exists() {
        if !overwrite {
            return Err(GarageError::Unsupported(format!(
                "{} already exists; pass --yes to replace it",
                destination.display()
            )));
        }
        fs::remove_dir_all(&destination)?;
    }
    fs::create_dir_all(destination.parent().unwrap_or_else(|| Path::new("/")))?;
    run(
        "cp",
        &["-R", &app.to_string_lossy(), &destination.to_string_lossy()],
    )?;
    Ok(destination)
}

fn find_app_bundle(root: &Path) -> Option<PathBuf> {
    fs::read_dir(root).ok()?.flatten().find_map(|entry| {
        let path = entry.path();
        path.extension()
            .is_some_and(|extension| extension == "app")
            .then_some(path)
    })
}

fn install_dmg(path: &Path, overwrite: bool) -> Result<PathBuf> {
    let output = run(
        "hdiutil",
        &["attach", "-nobrowse", "-readonly", &path.to_string_lossy()],
    )?;
    let mount = output
        .lines()
        .filter_map(|line| {
            line.split("/Volumes/")
                .nth(1)
                .map(|tail| PathBuf::from("/Volumes").join(tail.trim()))
        })
        .next_back()
        .ok_or_else(|| GarageError::Command("hdiutil did not report a mount point".into()))?;
    let result = (|| {
        let app = find_app_bundle(&mount)
            .ok_or_else(|| GarageError::Unsupported("DMG contains no .app bundle".into()))?;
        copy_app_bundle(&app, overwrite)
    })();
    let _ = Command::new("hdiutil")
        .args(["detach", &mount.to_string_lossy(), "-quiet"])
        .status();
    result
}

fn install_app_zip(path: &Path, overwrite: bool) -> Result<PathBuf> {
    let temp = tempfile::tempdir()?;
    if cfg!(target_os = "macos") {
        run(
            "ditto",
            &[
                "-x",
                "-k",
                &path.to_string_lossy(),
                &temp.path().to_string_lossy(),
            ],
        )?;
    } else {
        run(
            "unzip",
            &[
                "-q",
                &path.to_string_lossy(),
                "-d",
                &temp.path().to_string_lossy(),
            ],
        )?;
    }
    let app = find_app_bundle(temp.path())
        .ok_or_else(|| GarageError::Unsupported("zip contains no top-level .app bundle".into()))?;
    copy_app_bundle(&app, overwrite)
}

fn install_desktop(asset: &Asset, path: &Path, overwrite: bool) -> Result<InstallOutcome> {
    let lower = asset.label.to_lowercase();
    if cfg!(target_os = "macos") && lower.ends_with(".dmg") {
        return install_dmg(path, overwrite).map(|app| InstallOutcome::Desktop { app });
    }
    if cfg!(target_os = "macos") && lower.ends_with(".app.zip") {
        return install_app_zip(path, overwrite).map(|app| InstallOutcome::Desktop { app });
    }
    if cfg!(target_os = "linux") && lower.ends_with(".appimage") {
        let destination = bin_dir().join(executable_name(asset));
        copy_file(path, &destination, overwrite)?;
        return Ok(InstallOutcome::Desktop { app: destination });
    }
    Ok(InstallOutcome::DownloadOnly {
        path: path.to_path_buf(),
        reason: "this desktop package requires its native installer".into(),
    })
}

fn install_mobile(asset: &Asset, path: &Path) -> Result<(InstallOutcome, Option<String>)> {
    let lower = asset.label.to_lowercase();
    if lower.ends_with(".apk") {
        let device = android_devices().into_iter().next().ok_or_else(|| {
            GarageError::Device(
                "no Android device connected; enable adb debugging and connect a phone".into(),
            )
        })?;
        let before = android_packages(&device.id);
        run(
            "adb",
            &["-s", &device.id, "install", "-r", &path.to_string_lossy()],
        )?;
        let package = android_package_id(path).or_else(|| {
            let after = android_packages(&device.id);
            after.into_iter().find(|package| !before.contains(package))
        });
        return Ok((
            InstallOutcome::Mobile {
                platform: MobilePlatform::Android,
                device: device.id,
            },
            package,
        ));
    }
    if lower.ends_with(".ipa") || lower.ends_with(".app.zip") || lower.contains("xcarchive") {
        let device = ios_devices().into_iter().next().ok_or_else(|| {
            GarageError::Device("no iOS device connected and available to devicectl".into())
        })?;
        let package = ios_bundle_id(path);
        run(
            "xcrun",
            &[
                "devicectl",
                "device",
                "install",
                "app",
                "--device",
                &device.id,
                &path.to_string_lossy(),
            ],
        )?;
        return Ok((
            InstallOutcome::Mobile {
                platform: MobilePlatform::Ios,
                device: device.id,
            },
            package,
        ));
    }
    Err(GarageError::Unsupported(format!(
        "cannot install mobile asset {}",
        asset.label
    )))
}
