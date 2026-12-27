use crate::model::{Asset, AssetKind};

pub fn os_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "unknown"
    }
}

pub fn arch_name() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else {
        "unknown"
    }
}

pub fn host_summary() -> String {
    let os = match os_name() {
        "macos" => "macOS",
        "linux" => "Linux",
        "windows" => "Windows",
        other => other,
    };
    format!("{os} {}", arch_name())
}

fn os_matches(name: &str) -> bool {
    match os_name() {
        "macos" => ["darwin", "macos", "apple"]
            .iter()
            .any(|token| name.contains(token)),
        "linux" => name.contains("linux") || name.contains("unknown-linux"),
        "windows" => name.contains("windows") || name.contains("win32") || name.ends_with(".exe"),
        _ => false,
    }
}

fn arch_mentioned(name: &str) -> bool {
    ["aarch64", "arm64", "x86_64", "x64", "amd64", "universal"]
        .iter()
        .any(|token| name.contains(token))
}

fn arch_matches(name: &str) -> bool {
    if !arch_mentioned(name) || name.contains("universal") {
        return true;
    }
    match arch_name() {
        "arm64" => name.contains("aarch64") || name.contains("arm64"),
        "x86_64" => name.contains("x86_64") || name.contains("x64") || name.contains("amd64"),
        _ => false,
    }
}

pub fn compatible_host(asset: &Asset) -> bool {
    let name = asset.label.to_lowercase();
    if matches!(asset.kind, AssetKind::Mobile) {
        return true;
    }
    if matches!(
        asset.kind,
        AssetKind::Browser | AssetKind::Extension | AssetKind::Model | AssetKind::Other
    ) {
        return true;
    }
    os_matches(&name) && arch_matches(&name)
}

fn extension_preference(asset: &Asset) -> i32 {
    let name = asset.label.to_lowercase();
    match asset.kind {
        AssetKind::Desktop if name.ends_with(".dmg") => 50,
        AssetKind::Desktop if name.ends_with(".app.zip") => 45,
        AssetKind::Desktop if name.ends_with(".appimage") => 40,
        AssetKind::Mobile if name.ends_with(".apk") => 50,
        AssetKind::Mobile if name.ends_with(".ipa") => 45,
        AssetKind::Cli | AssetKind::Server if !name.contains('.') => 50,
        AssetKind::Cli | AssetKind::Server if name.ends_with(".exe") => 50,
        _ => 0,
    }
}

pub fn host_score(asset: &Asset) -> i32 {
    if !compatible_host(asset) {
        return i32::MIN;
    }
    let name = asset.label.to_lowercase();
    let mut score = extension_preference(asset);
    if name.contains("aarch64")
        || name.contains("arm64")
        || name.contains("x86_64")
        || name.contains("x64")
        || name.contains("amd64")
    {
        score += 10;
    }
    if name.contains("darwin")
        || name.contains("macos")
        || name.contains("linux")
        || name.contains("windows")
    {
        score += 10;
    }
    score
}

pub fn best_host_asset<'a>(assets: impl IntoIterator<Item = &'a Asset>) -> Option<&'a Asset> {
    assets
        .into_iter()
        .filter(|asset| compatible_host(asset))
        .max_by_key(|asset| host_score(asset))
}
