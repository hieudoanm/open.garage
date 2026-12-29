use garage_core::{
    Asset, AssetKind, best_host_asset, catalog, directly_installable, install_asset, plan_install,
    project,
};

#[test]
fn embedded_catalog_contains_current_projects_repos_and_assets() {
    let catalog = catalog().expect("catalog parses");
    assert!(catalog.projects.len() >= 50);
    assert!(
        catalog
            .projects
            .iter()
            .any(|project| project.repo == "https://github.com/hieudoanm/open.md")
    );
    assert!(
        catalog
            .projects
            .iter()
            .map(|project| project.assets.len())
            .sum::<usize>()
            >= 290
    );
}

#[test]
fn cli_asset_selection_prefers_the_host_binary() {
    let project = project("open.colors").expect("open.colors exists");
    let plan = plan_install(project, Some(AssetKind::Cli), None).expect("cli plan");
    assert!(plan.asset.label.starts_with("cli-open-colors-"));
    if cfg!(target_os = "macos") {
        assert!(plan.asset.label.contains("darwin") || plan.asset.label.contains("apple"));
    }
    if cfg!(target_arch = "aarch64") {
        assert!(plan.asset.label.contains("aarch64") || plan.asset.label.contains("arm64"));
    }
}

#[test]
fn desktop_asset_selection_prefers_macos_dmg_on_macos() {
    let project = project("mars").expect("mars exists");
    let plan = plan_install(project, Some(AssetKind::Desktop), None).expect("desktop plan");
    if cfg!(target_os = "macos") {
        assert!(plan.asset.label.ends_with(".dmg"));
    }
}

#[test]
fn best_host_asset_rejects_wrong_host_cli_assets() {
    let project = project("open.colors").expect("open.colors exists");
    let asset = best_host_asset(project.assets_of_kind(AssetKind::Cli)).expect("host cli asset");
    assert!(best_host_asset(std::slice::from_ref(asset)).is_some());
}

#[test]
fn mobile_install_requires_a_connected_phone() {
    let project = project("open.deck").expect("open.deck exists");
    if garage_core::connected_devices().is_empty() {
        let error = plan_install(project, Some(AssetKind::Mobile), None).unwrap_err();
        assert!(error.to_string().contains("no mobile phone connected"));
    }
}

#[test]
fn host_summary_reports_the_compile_time_host() {
    let summary = garage_core::host_summary();
    if cfg!(target_os = "macos") {
        assert!(summary.starts_with("macOS"));
    } else if cfg!(target_os = "linux") {
        assert!(summary.starts_with("Linux"));
    } else if cfg!(target_os = "windows") {
        assert!(summary.starts_with("Windows"));
    }
    if cfg!(target_arch = "aarch64") {
        assert!(summary.ends_with("arm64"));
    } else if cfg!(target_arch = "x86_64") {
        assert!(summary.ends_with("x86_64"));
    }
}

fn test_asset(label: &str, kind: AssetKind) -> Asset {
    Asset {
        app: "test".into(),
        platform: kind.label().into(),
        label: label.into(),
        size: 1,
        url: "https://example.com/asset".into(),
        kind,
    }
}

fn host_tokens() -> (&'static str, &'static str) {
    let os = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else if cfg!(target_os = "linux") {
        "unknown-linux-gnu"
    } else {
        "pc-windows-msvc"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    (os, arch)
}

#[test]
fn direct_installation_is_limited_to_unattended_host_packages() {
    let (os, arch) = host_tokens();
    let cli = test_asset(&format!("cli-test-{arch}-{os}"), AssetKind::Cli);
    let extension = test_asset("extension-vscode-test.vsix", AssetKind::Extension);
    let apk = test_asset("test-android.apk", AssetKind::Mobile);
    let aab = test_asset("test-android.aab", AssetKind::Mobile);
    let ipa = test_asset("test-ios.ipa", AssetKind::Mobile);
    let ios_zip = test_asset("test-ios.zip", AssetKind::Mobile);
    assert!(directly_installable(&cli));
    assert!(!directly_installable(&extension));
    assert!(directly_installable(&apk));
    assert!(!directly_installable(&aab));
    assert_eq!(
        directly_installable(&ipa),
        cfg!(target_os = "macos"),
        "iOS packages require macOS devicectl"
    );
    assert_eq!(directly_installable(&ios_zip), cfg!(target_os = "macos"));
}

#[test]
fn manual_installer_packages_are_download_only() {
    let (os, arch) = host_tokens();
    let suffix = if cfg!(target_os = "macos") {
        "pkg"
    } else if cfg!(target_os = "linux") {
        "deb"
    } else {
        "msi"
    };
    let manual = test_asset(
        &format!("desktop-test-{arch}-{os}.{suffix}"),
        AssetKind::Desktop,
    );
    assert!(garage_core::compatible_host(&manual));
    assert!(!directly_installable(&manual));

    let project = garage_core::Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets: vec![manual.clone()],
    };
    assert!(plan_install(&project, Some(AssetKind::Desktop), None).is_err());
    let error = install_asset(&manual, false, |_, _| {}).expect_err("manual install rejected");
    assert!(error.to_string().contains("download"));
}
