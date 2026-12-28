use std::ffi::OsString;
use std::sync::Mutex;

use garage_rune::control::{
    AssetGroup, AssetSection, asset_group, asset_section, assets_in_group, best_installable_asset,
    cycle_kind, download_asset, format_size, install_ready, keep_selection_visible,
    recommended_assets, select, select_next, select_previous, toggle_hide_empty, uninstall_asset,
    visible_projects,
};
use garage_rune::state::{KindFilter, State};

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

#[test]
fn catalog_loads_and_selects_first_project() {
    let state = State::new();
    assert!(state.error.is_empty(), "unexpected error: {}", state.error);
    assert!(state.selected.is_some());
    assert!(!visible_projects(&state).is_empty());
}

#[test]
fn query_filter_narrows_the_list() {
    let mut state = State::new();
    let full = visible_projects(&state).len();
    state.query.text = "zz-no-such-app".into();
    keep_selection_visible(&mut state);
    assert!(visible_projects(&state).is_empty());
    assert!(
        visible_projects(&state).len() <= full,
        "filter must not grow the list"
    );
}

#[test]
fn query_filter_matches_known_project() {
    let mut state = State::new();
    let first = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    state.query.text = first.clone();
    keep_selection_visible(&mut state);
    let visible = visible_projects(&state);
    assert!(visible.iter().any(|p| p.slug == first));
}

#[test]
fn kind_filter_cycles_and_restricts() {
    let mut state = State::new();
    assert_eq!(state.kind, KindFilter::All);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Desktop);
    for project in visible_projects(&state) {
        assert!(
            project
                .assets
                .iter()
                .any(|a| a.kind == garage_core::AssetKind::Desktop)
        );
    }
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Cli);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Mobile);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::All);
}

#[test]
fn selection_steps_wrap_around() {
    let mut state = State::new();
    let visible = visible_projects(&state);
    if visible.len() < 2 {
        return; // degenerate catalog — nothing to step through
    }
    let first = visible[0].slug.clone();
    state.selected = Some(first.clone());
    select_previous(&mut state);
    assert_ne!(state.selected.as_deref(), Some(first.as_str()));
    select_next(&mut state);
    assert_eq!(state.selected.as_deref(), Some(first.as_str()));
}

#[test]
fn selecting_clears_status() {
    let mut state = State::new();
    state.notice = "old".into();
    state.error = "bad".into();
    let slug = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    select(&mut state, &slug);
    assert_eq!(state.selected.as_deref(), Some(slug.as_str()));
    assert!(state.notice.is_empty());
    assert!(state.error.is_empty());
}

#[test]
fn selection_follows_filter_visibility() {
    let mut state = State::new();
    let hidden = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    state.selected = Some(hidden);
    state.query.text = "zz-no-such-app".into();
    keep_selection_visible(&mut state);
    // No visible project → selection cleared rather than pointing off-list.
    assert!(state.selected.is_none());
}

#[test]
fn formats_sizes() {
    assert_eq!(format_size(0), "0 B");
    assert_eq!(format_size(512), "512 B");
    assert_eq!(format_size(2048), "2.0 KB");
    assert_eq!(format_size(5 * 1024 * 1024), "5.0 MB");
    assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3.0 GB");
    assert_eq!(format_size(1536), "1.5 KB");
}

#[test]
fn installable_requires_host_compatibility() {
    let project = garage_core::Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets: vec![garage_core::Asset {
            app: "test".into(),
            platform: "cli".into(),
            label: "cli-test-no-known-operating-system".into(),
            size: 1,
            url: "https://example.com/asset".into(),
            kind: garage_core::AssetKind::Cli,
        }],
    };
    assert!(!garage_rune::control::installable(&project));
}

fn grouped_asset(label: &str, kind: garage_core::AssetKind) -> garage_core::Asset {
    garage_core::Asset {
        app: "test".into(),
        platform: kind.label().into(),
        label: label.into(),
        size: 1,
        url: "https://example.com/asset".into(),
        kind,
    }
}

#[test]
fn asset_groups_cover_every_requested_section_without_losing_assets() {
    let assets = vec![
        grouped_asset("app-macos.dmg", garage_core::AssetKind::Desktop),
        grouped_asset("app-android.apk", garage_core::AssetKind::Mobile),
        grouped_asset("cli-app-linux", garage_core::AssetKind::Cli),
        grouped_asset("server-app-linux", garage_core::AssetKind::Server),
        grouped_asset(
            "extension-vscode-app.vsix",
            garage_core::AssetKind::Extension,
        ),
        grouped_asset(
            "extension-zed-app.tar.gz",
            garage_core::AssetKind::Extension,
        ),
        grouped_asset("app-v3.crx", garage_core::AssetKind::Browser),
        grouped_asset(
            "extension-browser-app-v3.xpi",
            garage_core::AssetKind::Extension,
        ),
        grouped_asset("app-safari.zip", garage_core::AssetKind::Other),
        grouped_asset("app-chromium.zip", garage_core::AssetKind::Other),
        grouped_asset("app-sdk.tar.gz", garage_core::AssetKind::Other),
    ];
    let project = garage_core::Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets,
    };

    assert_eq!(asset_group(&project.assets[0]), AssetGroup::Desktop);
    assert_eq!(asset_group(&project.assets[1]), AssetGroup::Mobile);
    assert_eq!(asset_group(&project.assets[2]), AssetGroup::Cli);
    assert_eq!(asset_group(&project.assets[3]), AssetGroup::Cli);
    assert_eq!(
        asset_group(&project.assets[4]),
        AssetGroup::EditorExtensions
    );
    assert_eq!(
        asset_group(&project.assets[5]),
        AssetGroup::EditorExtensions
    );
    assert_eq!(
        asset_group(&project.assets[6]),
        AssetGroup::BrowserExtensions
    );
    assert_eq!(
        asset_group(&project.assets[7]),
        AssetGroup::BrowserExtensions
    );
    assert_eq!(
        asset_group(&project.assets[8]),
        AssetGroup::BrowserExtensions
    );
    assert_eq!(
        asset_group(&project.assets[9]),
        AssetGroup::BrowserExtensions
    );
    assert_eq!(asset_group(&project.assets[10]), AssetGroup::Other);

    let grouped = AssetGroup::ORDER
        .iter()
        .map(|group| assets_in_group(&project, *group).len())
        .sum::<usize>();
    assert_eq!(grouped, project.assets.len());
}

#[test]
fn asset_sections_split_platforms_and_extension_targets() {
    let cases = [
        (
            "desktop-linux-x86_64.AppImage",
            garage_core::AssetKind::Desktop,
            AssetSection::Linux,
        ),
        (
            "desktop-macos-x86_64.dmg",
            garage_core::AssetKind::Desktop,
            AssetSection::MacOs,
        ),
        (
            "desktop-windows-x86_64-setup.exe",
            garage_core::AssetKind::Desktop,
            AssetSection::Windows,
        ),
        (
            "cli-app-unknown-linux-gnu",
            garage_core::AssetKind::Cli,
            AssetSection::Linux,
        ),
        (
            "server-app-apple-darwin",
            garage_core::AssetKind::Server,
            AssetSection::MacOs,
        ),
        (
            "cli-app-pc-windows-msvc.exe",
            garage_core::AssetKind::Cli,
            AssetSection::Windows,
        ),
        (
            "app-android.apk",
            garage_core::AssetKind::Mobile,
            AssetSection::Android,
        ),
        (
            "app-ios.ipa",
            garage_core::AssetKind::Mobile,
            AssetSection::Ios,
        ),
        (
            "extension-jetbrains-app.zip",
            garage_core::AssetKind::Extension,
            AssetSection::JetBrains,
        ),
        (
            "extension-vscode-app.vsix",
            garage_core::AssetKind::Extension,
            AssetSection::VsCode,
        ),
        (
            "extension-zed-app.tar.gz",
            garage_core::AssetKind::Extension,
            AssetSection::Zed,
        ),
        (
            "extension-browser-app-v3.crx",
            garage_core::AssetKind::Extension,
            AssetSection::Chrome,
        ),
        (
            "app-v3.xpi",
            garage_core::AssetKind::Browser,
            AssetSection::Firefox,
        ),
        (
            "app-v3.zip",
            garage_core::AssetKind::Browser,
            AssetSection::BrowserOther,
        ),
        (
            "app-safari.zip",
            garage_core::AssetKind::Other,
            AssetSection::BrowserOther,
        ),
        (
            "app-chromium.zip",
            garage_core::AssetKind::Other,
            AssetSection::BrowserOther,
        ),
        (
            "app-sdk.tar.gz",
            garage_core::AssetKind::Other,
            AssetSection::Other,
        ),
    ];
    for (label, kind, expected) in cases {
        assert_eq!(
            asset_section(&grouped_asset(label, kind)),
            expected,
            "{label}"
        );
    }
}

#[test]
fn hide_empty_toggle_filters_projects_without_downloadable_assets() {
    let mut state = State::new();
    let full_count = visible_projects(&state).len();
    let Some(empty_slug) = garage_core::catalog().ok().and_then(|catalog| {
        catalog
            .projects
            .iter()
            .find(|project| project.assets.is_empty())
            .map(|project| project.slug.clone())
    }) else {
        return;
    };
    state.selected = Some(empty_slug.clone());
    assert!(visible_projects(&state).iter().any(|p| p.assets.is_empty()));

    toggle_hide_empty(&mut state);

    let filtered = visible_projects(&state);
    assert!(state.hide_empty);
    assert!(filtered.len() < full_count);
    assert!(filtered.iter().all(|p| !p.assets.is_empty()));
    assert_ne!(state.selected.as_deref(), Some(empty_slug.as_str()));

    toggle_hide_empty(&mut state);
    assert!(!state.hide_empty);
    assert_eq!(visible_projects(&state).len(), full_count);
}

#[test]
fn visible_projects_are_sorted_alphabetically() {
    let state = State::new();
    let titles = visible_projects(&state)
        .iter()
        .map(|project| project.title.to_lowercase())
        .collect::<Vec<_>>();
    let mut sorted = titles.clone();
    sorted.sort();
    assert_eq!(titles, sorted);
}

#[test]
fn recommended_assets_match_the_host_for_the_selected_app() {
    let state = State::new();
    let Some(project) = state.selected_project() else {
        return;
    };
    let recommendations = recommended_assets(project);
    assert!(!recommendations.is_empty());
    assert!(recommendations.len() <= 3);
    for asset in recommendations {
        assert!(matches!(
            asset.kind,
            garage_core::AssetKind::Desktop
                | garage_core::AssetKind::Cli
                | garage_core::AssetKind::Server
        ));
        assert!(garage_core::compatible_host(asset));
        assert!(garage_core::directly_installable(asset));
        assert!(!asset.url.is_empty());
        assert!(
            project
                .assets
                .iter()
                .any(|candidate| candidate.label == asset.label)
        );
    }
}

#[test]
fn best_installable_asset_is_the_first_recommendation() {
    let state = State::new();
    let Some(project) = state.selected_project() else {
        return;
    };
    assert_eq!(
        best_installable_asset(project).map(|asset| asset.label.as_str()),
        recommended_assets(project)
            .first()
            .map(|asset| asset.label.as_str())
    );
}

#[test]
fn best_installable_asset_follows_desktop_cli_server_priority() {
    if cfg!(target_os = "windows") {
        return;
    }
    let os = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else {
        "unknown-linux-gnu"
    };
    let suffix = if cfg!(target_os = "macos") {
        "dmg"
    } else {
        "AppImage"
    };
    // Asset names must match the host arch or compatible_host filters them
    // out — hardcoding aarch64 only ever passed on ARM runners.
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let project = garage_core::Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets: vec![
            grouped_asset(
                &format!("cli-app-{arch}-{os}"),
                garage_core::AssetKind::Cli,
            ),
            grouped_asset(
                &format!("desktop-app-{arch}-{os}.{suffix}"),
                garage_core::AssetKind::Desktop,
            ),
        ],
    };
    let asset = best_installable_asset(&project).expect("host-installable asset");
    assert_eq!(asset.kind, garage_core::AssetKind::Desktop);
}

#[test]
fn install_ready_rejects_manual_or_download_only_assets() {
    let state = State::new();
    let os = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else if cfg!(target_os = "linux") {
        "unknown-linux-gnu"
    } else {
        "pc-windows-msvc"
    };
    let suffix = if cfg!(target_os = "macos") {
        "pkg"
    } else if cfg!(target_os = "linux") {
        "deb"
    } else {
        "msi"
    };
    let manual = grouped_asset(
        &format!("desktop-app-aarch64-{os}.{suffix}"),
        garage_core::AssetKind::Desktop,
    );
    let extension = grouped_asset(
        "extension-vscode-app.vsix",
        garage_core::AssetKind::Extension,
    );
    assert!(!install_ready(&state, &manual));
    assert!(!install_ready(&state, &extension));
}

#[test]
fn mobile_install_requires_a_matching_connected_platform() {
    let mut state = State::new();
    let apk = grouped_asset("app-android.apk", garage_core::AssetKind::Mobile);
    state.mobile_platforms.clear();
    assert!(!install_ready(&state, &apk));
    state
        .mobile_platforms
        .push(garage_core::MobilePlatform::Android);
    assert!(install_ready(&state, &apk));
}

#[test]
fn missing_download_target_resets_busy_state_and_reports_an_error() {
    let mut state = State::new();
    download_asset(&mut state, "definitely-not-an-asset");
    assert!(!state.downloading);
    assert!(state.error.contains("asset"));
}

#[test]
fn missing_uninstall_target_resets_busy_state_and_reports_an_error() {
    let mut state = State::new();
    uninstall_asset(&mut state, Some("definitely-not-an-asset"));
    assert!(!state.uninstalling);
    assert!(state.error.contains("asset") || state.error.contains("installed target"));
}

#[test]
fn download_action_uses_the_download_cache_without_installing() {
    let _lock = ENV_LOCK.lock().expect("environment lock");
    let temp = tempfile::tempdir().expect("temporary directory");
    let downloads = temp.path().join("downloads");
    let _guard = EnvGuard::set_path("GARAGE_DOWNLOAD_DIR", &downloads);
    let mut state = State::new();
    let project = state.selected_project().expect("selected project");
    let asset = project
        .assets
        .iter()
        .find(|asset| !asset.url.is_empty())
        .expect("downloadable asset");
    let cached = garage_core::download::download_path(&downloads, asset);
    std::fs::create_dir_all(cached.parent().expect("cache parent")).expect("cache directory");
    std::fs::File::create(&cached)
        .expect("cache file")
        .set_len(asset.size)
        .expect("cache size");
    let label = asset.label.clone();

    download_asset(&mut state, &label);

    assert!(!state.downloading);
    assert!(state.error.is_empty(), "unexpected error: {}", state.error);
    assert!(state.notice.contains("downloaded to"));
}
