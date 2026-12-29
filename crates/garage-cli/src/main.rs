mod figlet;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use garage_core::{
    Asset, AssetKind, catalog, connected_devices, directly_installable, download_asset,
    download_dir, filtered_projects, install_project, project, uninstall_project,
};

mod tui;

#[derive(Debug, Parser)]
#[command(name = "garage", version, about = "Open Garage personal app store")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List projects in the catalog
    List {
        /// Filter by project, title, description or section
        query: Option<String>,
        /// Only projects with this asset kind
        #[arg(long)]
        kind: Option<String>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// List release assets for one project
    Assets {
        /// Project slug or title
        app: String,
        /// Filter asset kind
        #[arg(long)]
        kind: Option<String>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Download release assets without installing them
    Download {
        /// Project slug or title
        app: String,
        /// Asset kind: cli, server, desktop, mobile, browser, extension, other
        #[arg(long)]
        kind: Option<String>,
        /// Exact asset label
        #[arg(long)]
        asset: Option<String>,
        /// Download all compatible assets matching the kind
        #[arg(long)]
        all: bool,
        /// Download directory (default: ~/.open.garage/downloads)
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Download and install an app artifact
    Install {
        /// Project slug or title
        app: String,
        /// Asset kind: cli, server, desktop or mobile
        #[arg(long)]
        kind: Option<String>,
        /// Exact asset label
        #[arg(long)]
        asset: Option<String>,
        /// Replace an existing binary/app bundle
        #[arg(long)]
        yes: bool,
    },
    /// Uninstall a detected app artifact
    Uninstall {
        /// Project slug or title
        app: String,
        /// Asset kind: cli, server, desktop or mobile
        #[arg(long)]
        kind: Option<String>,
        /// Exact asset label
        #[arg(long)]
        asset: Option<String>,
    },
    /// Show connected mobile devices
    Devices {
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Show local installation environment diagnostics
    Doctor,
    /// Open the interactive terminal UI
    Tui,
}

fn parse_kind(value: Option<&str>) -> Result<Option<AssetKind>, String> {
    value
        .map(|value| AssetKind::parse(value).ok_or_else(|| format!("unknown asset kind `{value}`")))
        .transpose()
}

fn progress(label: &str) -> impl FnMut(u64, u64) {
    let mut next = 0_u64;
    move |done, total| {
        if total > 0 && done >= next {
            eprintln!(
                "{label}: {:.0}% ({done}/{total} bytes)",
                done as f64 * 100.0 / total as f64
            );
            next = ((done / (total / 10).max(1)) + 1) * (total / 10).max(1);
        }
    }
}

fn command_list(query: Option<String>, kind: Option<String>, json: bool) -> Result<(), String> {
    let kind = parse_kind(kind.as_deref())?;
    let projects = filtered_projects(query.as_deref(), kind).map_err(|error| error.to_string())?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&projects).map_err(|error| error.to_string())?
        );
        return Ok(());
    }
    for project in projects {
        let mut counts = std::collections::BTreeMap::new();
        for asset in &project.assets {
            *counts.entry(asset.kind.label()).or_insert(0_usize) += 1;
        }
        let kinds = counts
            .iter()
            .map(|(kind, count)| format!("{kind}:{count}"))
            .collect::<Vec<_>>()
            .join(" ");
        println!(
            "{:<28} {:<18} {:<28} {}",
            project.slug, project.section, project.title, kinds
        );
    }
    Ok(())
}

fn command_assets(app: &str, kind: Option<String>, json: bool) -> Result<(), String> {
    let kind = parse_kind(kind.as_deref())?;
    let project = project(app).map_err(|error| error.to_string())?;
    let assets = project
        .assets
        .iter()
        .filter(|asset| kind.is_none_or(|kind| asset.kind == kind))
        .collect::<Vec<_>>();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&assets).map_err(|error| error.to_string())?
        );
        return Ok(());
    }
    let mobile_platforms = if assets.iter().any(|asset| asset.kind == AssetKind::Mobile) {
        connected_devices()
            .into_iter()
            .map(|device| device.platform)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    for asset in assets {
        let mobile_detectable = asset.kind != AssetKind::Mobile
            || garage_core::asset_mobile_platform(asset)
                .is_some_and(|platform| mobile_platforms.contains(&platform));
        let install_ready =
            directly_installable(asset) && (asset.kind != AssetKind::Mobile || mobile_detectable);
        let status = if mobile_detectable && garage_core::installed_asset(asset).is_some() {
            "installed"
        } else if install_ready {
            "install"
        } else {
            "download"
        };
        println!(
            "{:<10} {:<9} {:>12}  {}",
            asset.kind.label(),
            status,
            asset.size,
            asset.label
        );
    }
    Ok(())
}

fn choose_download_assets(
    project: &garage_core::Project,
    kind: Option<AssetKind>,
    label: Option<&str>,
    all: bool,
) -> Result<Vec<Asset>, String> {
    if let Some(label) = label {
        let asset = project
            .assets
            .iter()
            .find(|asset| asset.label == label)
            .ok_or_else(|| format!("asset `{label}` not found"))?;
        return Ok(vec![asset.clone()]);
    }
    let candidates = project
        .assets
        .iter()
        .filter(|asset| kind.is_none_or(|kind| asset.kind == kind))
        .filter(|asset| all || garage_core::compatible_host(asset))
        .cloned()
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Err(format!("no compatible assets for {}", project.slug));
    }
    if all {
        Ok(candidates)
    } else {
        let best = garage_core::best_host_asset(candidates.iter())
            .ok_or_else(|| "no compatible host asset".to_string())?;
        Ok(vec![best.clone()])
    }
}

fn command_download(
    app: &str,
    kind: Option<String>,
    label: Option<String>,
    all: bool,
    output: Option<PathBuf>,
) -> Result<(), String> {
    let kind = parse_kind(kind.as_deref())?;
    let project = project(app).map_err(|error| error.to_string())?;
    let root = output.unwrap_or_else(download_dir);
    let assets = choose_download_assets(project, kind, label.as_deref(), all)?;
    for asset in assets {
        let path = download_asset(&asset, &root, progress(&asset.label))
            .map_err(|error| error.to_string())?;
        println!("{}", path.display());
    }
    Ok(())
}

fn command_install(
    app: &str,
    kind: Option<String>,
    label: Option<String>,
    yes: bool,
) -> Result<(), String> {
    let kind = parse_kind(kind.as_deref())?;
    let project = project(app).map_err(|error| error.to_string())?;
    let outcome =
        install_project(project, kind, label.as_deref(), yes).map_err(|error| error.to_string())?;
    println!("{}", outcome.message());
    Ok(())
}

fn command_uninstall(app: &str, kind: Option<String>, label: Option<String>) -> Result<(), String> {
    let kind = parse_kind(kind.as_deref())?;
    let project = project(app).map_err(|error| error.to_string())?;
    let outcome =
        uninstall_project(project, kind, label.as_deref()).map_err(|error| error.to_string())?;
    println!("{}", outcome.uninstalled_message());
    Ok(())
}

fn command_devices(json: bool) -> Result<(), String> {
    let devices = connected_devices();
    if json {
        let rows = devices
            .iter()
            .map(|device| serde_json::json!({"platform": device.platform.label(), "id": device.id, "name": device.name}))
            .collect::<Vec<_>>();
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())?
        );
    } else if devices.is_empty() {
        println!("no mobile devices connected");
    } else {
        for device in devices {
            println!(
                "{:<8} {:<24} {}",
                device.platform.label(),
                device.id,
                device.name
            );
        }
    }
    Ok(())
}

fn command_doctor() {
    let catalog = catalog().expect("embedded catalog must parse");
    let home = garage_core::download::garage_home();
    let downloads = download_dir();
    println!(
        "catalog: {} projects, {} assets",
        catalog.projects.len(),
        catalog
            .projects
            .iter()
            .map(|project| project.assets.len())
            .sum::<usize>()
    );
    println!("home: {}", home.display());
    println!("downloads: {}", downloads.display());
    println!(
        "bin: {}",
        std::env::var_os("GARAGE_BIN_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(dirs_home_bin)
            .display()
    );
    println!(
        "host: {} {}",
        garage_core::platform::os_name(),
        garage_core::platform::arch_name()
    );
    println!("adb: {}", command_exists("adb"));
    println!("devicectl: {}", command_exists("xcrun"));
    println!("mobile devices: {}", connected_devices().len());
}

fn dirs_home_bin() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".local/bin"))
        .unwrap_or_else(|| PathBuf::from("~/.local/bin"))
}

fn command_exists(program: &str) -> &'static str {
    match std::process::Command::new(program)
        .arg("--version")
        .output()
    {
        Ok(output) if output.status.success() => "available",
        _ => "unavailable",
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Some(Command::List { query, kind, json }) => command_list(query, kind, json),
        Some(Command::Assets { app, kind, json }) => command_assets(&app, kind, json),
        Some(Command::Download {
            app,
            kind,
            asset,
            all,
            output,
        }) => command_download(&app, kind, asset, all, output),
        Some(Command::Install {
            app,
            kind,
            asset,
            yes,
        }) => command_install(&app, kind, asset, yes),
        Some(Command::Uninstall { app, kind, asset }) => command_uninstall(&app, kind, asset),
        Some(Command::Devices { json }) => command_devices(json),
        Some(Command::Doctor) => {
            command_doctor();
            Ok(())
        }
        Some(Command::Tui) | None => tui::run().map_err(|error| error.to_string()),
    }
}

fn main() -> ExitCode {
    eprintln!("{}", figlet::self_banner());
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("garage: {error}");
            ExitCode::FAILURE
        }
    }
}
