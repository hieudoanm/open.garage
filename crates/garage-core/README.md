# garage-core

The shared engine of the Open Garage personal app store: catalog model,
platform matching, downloads, install planning/execution and mobile device
detection. Pure library — every client (`garage` CLI, the Rune desktop
storefront) is a thin shell over it.

## Usage

```rust
use garage_core::{filtered_projects, install_project, project};

let projects = filtered_projects(Some("csv"), None)?;
for project in projects {
    println!("{} — {}", project.slug, project.description);
}

let project = project("open.csv")?;
let outcome = install_project(project, None, None, false)?;
println!("{}", outcome.message());
```

## API surface

| Item | Purpose |
| ---- | ------- |
| `catalog()` / `project(slug)` / `filtered_projects(query, kind)` | Access the embedded catalog (parsed once, `OnceLock`-cached) |
| `Catalog` / `Project` / `Asset` / `AssetKind` | The data model — assets are typed `cli/server/desktop/mobile/browser/extension/model/other` |
| `host_summary()` / `best_host_asset()` / `compatible_host()` | Detect the running OS/arch and match assets by name tokens (`darwin`, `aarch64`…) |
| `download_asset()` / `download_dir()` | Streaming downloads into `~/.open.garage/downloads` (overridable) |
| `plan_install()` / `install_project()` / `install_asset()` | Pick the best asset and install: CLI binaries onto PATH, desktop `.app` bundles into `/Applications`, mobile apps onto connected devices |
| `installed_asset()` / `uninstall_asset()` / `uninstall_project()` | Detect installed CLI binaries, desktop bundles/AppImages and registered mobile packages, then remove them explicitly |
| `connected_devices()` / `MobileDevice` / `MobilePlatform` | Detect Android/iOS devices for mobile installs |
| `directly_installable()` | Whether an artifact supports unattended installation on this host (mobile devices still must be connected) |
| `InstallOutcome` / `InstallOutcome::message()` | What happened: `Cli` / `Desktop` / `Mobile` |

## Install semantics

`install` means an unattended installation whose result is immediately usable.
Anything outside that contract remains downloadable, but is rejected by the
install path before bytes are downloaded.

- **CLI/server assets** — direct binaries download, become executable and
  install into the user's local bin directory; archived CLI assets are
  download-only.
- **Desktop assets** — on macOS a `.dmg` or `.app.zip` installs the `.app`;
  on Linux an AppImage installs as an executable. Native installer packages
  (`.msi`, setup `.exe`, `.deb`, `.rpm`, `.pkg`) are download-only.
- **Mobile assets** — Android `.apk` files install through `adb`; iOS `.ipa`
  and app archives install through `devicectl`. A matching connected device is
  required before downloading.
- **Non-installable kinds** (`browser`, `extension`, `model`, `other`) are
  download-only.
- **Uninstall is explicit and identity-based** — CLI/server removal targets
  the deterministic user-bin path; desktop removal targets the detected `.app`
  or AppImage path; mobile removal uses the package/bundle identity recorded
  during install or recovered from the cached artifact. Download-only kinds
  are never uninstalled.

## Configuration

| Variable | Effect |
| -------- | ------ |
| `GARAGE_HOME` | Root of garage state (default `~/.open.garage`) |
| `GARAGE_DOWNLOAD_DIR` | Download target (default `$GARAGE_HOME/downloads`) |

## The catalog snapshot

`data/catalog.json` is compiled in via `include_str!` — the binary is fully
offline after build. The file is generated, not handwritten; see the crate's
`AGENTS.md` for the regeneration contract.
