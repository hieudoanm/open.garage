use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::catalog::project;
use crate::device::{MobilePlatform, connected_devices};
use crate::download::{download_dir, download_path, garage_home};
use crate::error::{GarageError, Result};
use crate::model::{Asset, AssetKind};
use crate::platform::compatible_host;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installation {
    Cli {
        binary: PathBuf,
    },
    Desktop {
        app: PathBuf,
    },
    Mobile {
        platform: MobilePlatform,
        device: String,
        package: String,
    },
}

impl Installation {
    pub fn description(&self) -> String {
        match self {
            Self::Cli { binary } => format!("CLI binary at {}", binary.display()),
            Self::Desktop { app } => format!("desktop app at {}", app.display()),
            Self::Mobile {
                platform,
                device,
                package,
            } => format!("{} app {package} on {device}", platform.label()),
        }
    }

    pub fn uninstalled_message(&self) -> String {
        format!("uninstalled {}", self.description())
    }

    fn target(&self) -> String {
        match self {
            Self::Cli { binary } | Self::Desktop { app: binary } => {
                binary.to_string_lossy().to_string()
            }
            Self::Mobile { package, .. } => package.clone(),
        }
    }

    fn device(&self) -> Option<String> {
        match self {
            Self::Mobile { device, .. } => Some(device.clone()),
            _ => None,
        }
    }

    fn platform(&self) -> Option<String> {
        match self {
            Self::Mobile { platform, .. } => Some(platform.label().to_string()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstallationRecord {
    app: String,
    label: String,
    kind: String,
    target: String,
    platform: Option<String>,
    device: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct InstallationRegistry {
    #[serde(default)]
    installations: Vec<InstallationRecord>,
}

fn registry_path() -> PathBuf {
    garage_home().join("installations.json")
}

fn load_registry() -> Vec<InstallationRecord> {
    fs::read_to_string(registry_path())
        .ok()
        .and_then(|contents| serde_json::from_str::<InstallationRegistry>(&contents).ok())
        .map(|registry| registry.installations)
        .unwrap_or_default()
}

fn save_registry(records: &[InstallationRecord]) -> Result<()> {
    let path = registry_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let contents = serde_json::to_string_pretty(&InstallationRegistry {
        installations: records.to_vec(),
    })?;
    fs::write(path, contents)?;
    Ok(())
}

pub(crate) fn record_installation(asset: &Asset, installation: &Installation) {
    let mut records = load_registry();
    records.retain(|record| {
        !(record.app == asset.app
            && record.label == asset.label
            && record.kind == asset.kind.label())
    });
    records.push(InstallationRecord {
        app: asset.app.clone(),
        label: asset.label.clone(),
        kind: asset.kind.label().to_string(),
        target: installation.target(),
        platform: installation.platform(),
        device: installation.device(),
    });
    let _ = save_registry(&records);
}

fn remove_installation_record(asset: &Asset) {
    let mut records = load_registry();
    records.retain(|record| {
        !(record.app == asset.app
            && record.label == asset.label
            && record.kind == asset.kind.label())
    });
    let _ = save_registry(&records);
}

fn registry_record(asset: &Asset) -> Option<InstallationRecord> {
    load_registry().into_iter().find(|record| {
        record.app == asset.app && record.label == asset.label && record.kind == asset.kind.label()
    })
}

pub(crate) fn bin_dir() -> PathBuf {
    std::env::var_os("GARAGE_BIN_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".local/bin")))
        .unwrap_or_else(|| PathBuf::from("bin"))
}

pub(crate) fn executable_name(asset: &Asset) -> String {
    let mut name = asset.label.trim_end_matches(".exe").to_lowercase();
    for prefix in ["cli-", "server-"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            name = rest.to_string();
        }
    }
    for token in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "x86_64-unknown-linux-gnu",
        "aarch64-pc-windows-msvc",
        "x86_64-pc-windows-msvc",
        "darwin-arm64",
        "darwin-amd64",
        "linux-arm64",
        "linux-amd64",
        "windows-arm64",
        "windows-amd64",
    ] {
        name = name.replace(token, "");
    }
    name.trim_matches('-').replace('_', "-")
}

fn cli_install_path(asset: &Asset) -> PathBuf {
    let name = executable_name(asset);
    bin_dir().join(if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name
    })
}

pub(crate) fn applications_dir() -> Result<PathBuf> {
    let system = PathBuf::from("/Applications");
    if cfg!(target_os = "macos") && system.is_dir() && fs::metadata(&system).is_ok() {
        return Ok(system);
    }
    let home = dirs::home_dir()
        .ok_or_else(|| GarageError::Unsupported("cannot locate home directory".into()))?;
    Ok(home.join("Applications"))
}

fn application_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/Applications"));
    }
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join("Applications"));
    }
    dirs
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !value.is_empty() && !values.contains(&value) {
        values.push(value);
    }
}

fn desktop_label_candidate(label: &str) -> Option<String> {
    let lower = label.to_lowercase();
    let mut end = label.len();
    for extension in [
        ".app.zip",
        ".dmg",
        ".appimage",
        ".exe",
        ".msi",
        ".deb",
        ".rpm",
    ] {
        if lower.ends_with(extension) {
            end = label.len() - extension.len();
            break;
        }
    }
    let mut stem = label[..end].to_string();
    for marker in ["-0.", "_0.", "-v0.", "_v0."] {
        if let Some(position) = stem.find(marker) {
            stem.truncate(position);
        }
    }
    let stem = stem.trim_matches(['-', '_', '.']).to_string();
    (!stem.is_empty()).then_some(stem)
}

fn app_name_candidates(asset: &Asset) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(project) = project(&asset.app) {
        let title = project.title.trim();
        push_unique(&mut names, title.to_string());
        push_unique(&mut names, title.split_whitespace().collect());
        push_unique(&mut names, title.replace(' ', "-"));
    }
    if let Some(candidate) = desktop_label_candidate(&asset.label) {
        push_unique(&mut names, candidate);
    }
    names
}

fn desktop_install_path(asset: &Asset) -> Option<PathBuf> {
    let lower = asset.label.to_lowercase();
    if cfg!(target_os = "linux") && lower.ends_with(".appimage") {
        let path = bin_dir().join(executable_name(asset));
        return path.is_file().then_some(path);
    }
    if !cfg!(target_os = "macos") || !(lower.ends_with(".dmg") || lower.ends_with(".app.zip")) {
        return None;
    }
    for directory in application_dirs() {
        for name in app_name_candidates(asset) {
            let path = directory.join(format!("{name}.app"));
            if path.is_dir() {
                return Some(path);
            }
        }
    }
    None
}

pub(crate) fn asset_mobile_platform(asset: &Asset) -> Option<MobilePlatform> {
    let name = asset.label.to_lowercase();
    if name.ends_with(".apk") || name.ends_with(".aab") || name.contains("android") {
        Some(MobilePlatform::Android)
    } else if name.ends_with(".ipa") || name.contains("ios") || name.contains("xcarchive") {
        Some(MobilePlatform::Ios)
    } else {
        None
    }
}

fn aapt_programs() -> Vec<PathBuf> {
    let mut programs = vec![PathBuf::from("aapt")];
    let mut roots = Vec::new();
    for variable in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(root) = std::env::var_os(variable) {
            roots.push(PathBuf::from(root));
        }
    }
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join("Library/Android/sdk"));
        roots.push(home.join("Android/Sdk"));
    }
    for root in roots {
        let build_tools = root.join("build-tools");
        let Ok(entries) = fs::read_dir(build_tools) else {
            continue;
        };
        let mut versions = entries.flatten().collect::<Vec<_>>();
        versions.sort_by_key(|entry| entry.file_name());
        for entry in versions.into_iter().rev() {
            for name in ["aapt", "aapt.exe"] {
                let program = entry.path().join(name);
                if program.is_file() {
                    programs.push(program);
                }
            }
        }
    }
    programs
}

pub(crate) fn android_package_id(path: &Path) -> Option<String> {
    if !path.extension().is_some_and(|extension| extension == "apk") {
        return None;
    }
    for program in aapt_programs() {
        let output = Command::new(program)
            .args(["dump", "badging", &path.to_string_lossy()])
            .output();
        let Ok(output) = output else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if let Some(rest) = line.strip_prefix("package: name='") {
                return rest.split('\'').next().map(str::to_string);
            }
        }
    }
    None
}

fn extract_zip(path: &Path, destination: &Path) -> Option<()> {
    let status = if cfg!(target_os = "macos") {
        Command::new("ditto")
            .args([
                "-x",
                "-k",
                &path.to_string_lossy(),
                &destination.to_string_lossy(),
            ])
            .status()
            .ok()?
    } else {
        Command::new("unzip")
            .args([
                "-q",
                &path.to_string_lossy(),
                "-d",
                &destination.to_string_lossy(),
            ])
            .status()
            .ok()?
    };
    status.success().then_some(())
}

fn find_info_plist(root: &Path, depth: usize) -> Option<PathBuf> {
    if depth > 8 {
        return None;
    }
    for entry in fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "app") {
            for candidate in [path.join("Info.plist"), path.join("Contents/Info.plist")] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        if path.is_dir()
            && let Some(candidate) = find_info_plist(&path, depth + 1)
        {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn ios_bundle_id(path: &Path) -> Option<String> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let lower = path.to_string_lossy().to_lowercase();
    if !(lower.ends_with(".ipa")
        || lower.ends_with(".app.zip")
        || lower.ends_with(".xcarchive.zip"))
    {
        return None;
    }
    let temp = tempfile::tempdir().ok()?;
    extract_zip(path, temp.path())?;
    let plist = find_info_plist(temp.path(), 0)?;
    let output = Command::new("plutil")
        .args([
            "-extract",
            "CFBundleIdentifier",
            "raw",
            "-o",
            "-",
            &plist.to_string_lossy(),
        ])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|bundle| !bundle.is_empty())
}

fn cached_mobile_package(asset: &Asset) -> Option<String> {
    let path = download_path(&download_dir(), asset);
    if !path.is_file() {
        return None;
    }
    match asset_mobile_platform(asset)? {
        MobilePlatform::Android => android_package_id(&path),
        MobilePlatform::Ios => ios_bundle_id(&path),
    }
}

fn android_package_installed(device: &str, package: &str) -> bool {
    let Ok(output) = Command::new("adb")
        .args(["-s", device, "shell", "pm", "list", "packages"])
        .output()
    else {
        return false;
    };
    output.status.success()
        && String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| line == format!("package:{package}"))
}

fn ios_package_installed(device: &str, package: &str) -> bool {
    let Ok(output) = Command::new("xcrun")
        .args([
            "devicectl",
            "device",
            "info",
            "apps",
            "--device",
            device,
            "--bundle-id",
            package,
        ])
        .output()
    else {
        return false;
    };
    output.status.success() && String::from_utf8_lossy(&output.stdout).contains(package)
}

fn mobile_package_installed(platform: MobilePlatform, device: &str, package: &str) -> bool {
    match platform {
        MobilePlatform::Android => android_package_installed(device, package),
        MobilePlatform::Ios => ios_package_installed(device, package),
    }
}

fn mobile_installation(asset: &Asset) -> Option<Installation> {
    let platform = asset_mobile_platform(asset)?;
    let devices = connected_devices()
        .into_iter()
        .filter(|device| device.platform == platform)
        .collect::<Vec<_>>();
    if devices.is_empty() {
        return None;
    }
    let package = registry_record(asset)
        .map(|record| record.target)
        .filter(|target| !target.is_empty())
        .or_else(|| cached_mobile_package(asset))?;
    devices
        .into_iter()
        .find(|device| mobile_package_installed(platform, &device.id, &package))
        .map(|device| Installation::Mobile {
            platform,
            device: device.id,
            package,
        })
}

fn recorded_installation(asset: &Asset) -> Option<Installation> {
    let record = registry_record(asset)?;
    let target = PathBuf::from(&record.target);
    match asset.kind {
        AssetKind::Cli | AssetKind::Server if target.is_file() => {
            Some(Installation::Cli { binary: target })
        }
        AssetKind::Desktop if target.exists() => Some(Installation::Desktop { app: target }),
        _ => None,
    }
}

pub fn installed_asset(asset: &Asset) -> Option<Installation> {
    if matches!(
        asset.kind,
        AssetKind::Cli | AssetKind::Server | AssetKind::Desktop
    ) && !compatible_host(asset)
    {
        return None;
    }
    if let Some(installation) = recorded_installation(asset) {
        return Some(installation);
    }
    match asset.kind {
        AssetKind::Cli | AssetKind::Server => {
            let binary = cli_install_path(asset);
            binary.is_file().then_some(Installation::Cli { binary })
        }
        AssetKind::Desktop => desktop_install_path(asset).map(|app| Installation::Desktop { app }),
        AssetKind::Mobile => mobile_installation(asset),
        _ => None,
    }
}

fn run_removal(program: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(program).args(args).output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(GarageError::Command(format!(
            "{} {}: {}",
            program,
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

pub fn uninstall_asset(asset: &Asset) -> Result<Installation> {
    let installation = installed_asset(asset)
        .ok_or_else(|| GarageError::NotFound(format!("installed target for `{}`", asset.label)))?;
    match &installation {
        Installation::Cli { binary } => fs::remove_file(binary)?,
        Installation::Desktop { app } if app.is_dir() => fs::remove_dir_all(app)?,
        Installation::Desktop { app } => fs::remove_file(app)?,
        Installation::Mobile {
            platform: MobilePlatform::Android,
            device,
            package,
        } => run_removal("adb", &["-s", device, "uninstall", package])?,
        Installation::Mobile {
            platform: MobilePlatform::Ios,
            device,
            package,
        } => run_removal(
            "xcrun",
            &[
                "devicectl",
                "device",
                "uninstall",
                "app",
                "--device",
                device,
                package,
            ],
        )?,
    }
    remove_installation_record(asset);
    Ok(installation)
}

pub(crate) fn android_packages(device: &str) -> Vec<String> {
    let Ok(output) = Command::new("adb")
        .args(["-s", device, "shell", "pm", "list", "packages"])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("package:").map(str::to_string))
        .collect()
}
