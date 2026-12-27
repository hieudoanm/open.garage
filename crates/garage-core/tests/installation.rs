use std::ffi::OsString;
use std::fs;
use std::sync::Mutex;

use garage_core::{
    Asset, AssetKind, Installation, Project, installed_asset, uninstall_asset, uninstall_project,
};

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard {
    key: &'static str,
    original: Option<OsString>,
}

impl EnvGuard {
    fn set_path(key: &'static str, value: &std::path::Path) -> Self {
        let original = std::env::var_os(key);
        unsafe {
            std::env::set_var(key, value);
        }
        Self { key, original }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        unsafe {
            if let Some(original) = &self.original {
                std::env::set_var(self.key, original);
            } else {
                std::env::remove_var(self.key);
            }
        }
    }
}

fn cli_asset(label: &str) -> Asset {
    Asset {
        app: "test".into(),
        platform: "cli".into(),
        label: label.into(),
        size: 1,
        url: "https://example.com/asset".into(),
        kind: AssetKind::Cli,
    }
}

#[test]
fn detects_and_uninstalls_cli_binary_in_the_user_bin_dir() {
    let _lock = ENV_LOCK.lock().expect("environment lock");
    let temp = tempfile::tempdir().expect("temporary directory");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).expect("bin directory");
    let _bin_guard = EnvGuard::set_path("GARAGE_BIN_DIR", &bin);
    let _home_guard = EnvGuard::set_path("GARAGE_HOME", &temp.path().join("home"));
    let asset = cli_asset("cli-open-md-aarch64-apple-darwin");
    let binary = bin.join(if cfg!(windows) {
        "open-md.exe"
    } else {
        "open-md"
    });
    fs::write(&binary, b"binary").expect("installed binary fixture");

    let installation = installed_asset(&asset).expect("detected CLI installation");
    assert_eq!(
        installation,
        Installation::Cli {
            binary: binary.clone()
        }
    );

    let removed = uninstall_asset(&asset).expect("uninstall CLI binary");
    assert_eq!(removed, installation);
    assert!(!binary.exists());
    assert!(installed_asset(&asset).is_none());
}

#[test]
fn uninstall_reports_when_no_cli_installation_is_detected() {
    let _lock = ENV_LOCK.lock().expect("environment lock");
    let temp = tempfile::tempdir().expect("temporary directory");
    let _bin_guard = EnvGuard::set_path("GARAGE_BIN_DIR", temp.path());
    let _home_guard = EnvGuard::set_path("GARAGE_HOME", &temp.path().join("home"));
    let asset = cli_asset("cli-open-md-aarch64-apple-darwin");

    let error = uninstall_asset(&asset).expect_err("missing installation");
    assert!(error.to_string().contains("installed target"));
}

#[test]
fn project_uninstall_prefers_a_detected_cli_over_a_missing_desktop_installation() {
    let _lock = ENV_LOCK.lock().expect("environment lock");
    let temp = tempfile::tempdir().expect("temporary directory");
    let bin = temp.path().join("bin");
    fs::create_dir_all(&bin).expect("bin directory");
    let _bin_guard = EnvGuard::set_path("GARAGE_BIN_DIR", &bin);
    let _home_guard = EnvGuard::set_path("GARAGE_HOME", &temp.path().join("home"));
    let os = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else if cfg!(target_os = "linux") {
        "unknown-linux-gnu"
    } else {
        "pc-windows-msvc"
    };
    let binary = bin.join(if cfg!(windows) {
        "open-md.exe"
    } else {
        "open-md"
    });
    fs::write(&binary, b"binary").expect("installed binary fixture");
    let mut desktop = cli_asset(&format!("zz-missing-desktop-aarch64-{os}.dmg"));
    desktop.kind = AssetKind::Desktop;
    let cli = cli_asset(&format!("cli-open-md-aarch64-{os}"));
    let project = Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets: vec![desktop, cli],
    };

    let removed = uninstall_project(&project, None, None).expect("uninstall detected CLI");
    assert_eq!(removed, Installation::Cli { binary });
}
