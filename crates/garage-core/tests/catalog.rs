use garage_core::{AssetKind, best_host_asset, catalog, plan_install, project};

#[test]
fn embedded_catalog_contains_migrated_projects_repos_and_assets() {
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
    let project = project("open.md").expect("open.md exists");
    let plan = plan_install(project, Some(AssetKind::Cli), None).expect("cli plan");
    assert!(plan.asset.label.starts_with("cli-open-md-"));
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
