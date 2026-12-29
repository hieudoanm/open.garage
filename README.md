# Open Garage

Open Garage is a personal app store for Hieu Doan's public projects. It
maintains a generated catalog of current projects, repositories and
latest-release assets, and exposes the same catalog through:

- `garage` — command-line downloader/installer
- `garage tui` — interactive terminal UI
- `Open Garage` — native Rune desktop app in `packages/apps/cross/rune`

CLI and server binaries are installed into `~/.local/bin` (or
`$GARAGE_BIN_DIR`). Desktop apps are installed into `/Applications` when
writable, otherwise `~/Applications`. Android packages install through `adb`
only when a device is connected; iOS packages use `xcrun devicectl` when a
device is available. Install actions are reserved for compatible artifacts that
can be installed unattended and used immediately: direct CLI/server binaries,
macOS app bundles, Linux AppImages, and mobile packages for a connected device.
Native installer packages, archives, browser/editor extensions and artifacts for
other hosts remain available through explicit download actions instead. CLI,
desktop and mobile installations can be removed again when their installed
target is detected.

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo run -p garage-cli -- list
cargo run -p garage-cli -- assets open.colors
cargo run -p garage-cli -- download open.colors --kind cli
cargo run -p garage-cli -- download open.colors --kind cli --all
cargo run -p garage-cli -- install open.colors --kind cli
cargo run -p garage-cli -- uninstall open.colors --kind cli
cargo run -p garage-cli -- devices
cargo run -p garage-cli -- doctor
cargo run -p garage-cli -- tui
```

The Rune desktop crate is intentionally standalone because Rune is pinned by git
revision:

```bash
cd packages/apps/cross/rune
cargo test
cargo run
./scripts/package-app.sh
```

Catalog data lives in `crates/garage-core/data/catalog.json` and is embedded in
the binaries at compile time. Curated project titles and sections live in
`data/projects.csv`; regenerate both the embedded and landing copies after
projects, repositories or release assets change:

```bash
make catalog
```
