# packages/apps/desktop — Open Garage desktop clients

Native desktop storefronts for the fleet. Every client presents the embedded
catalog from [`crates/garage-core`](../../../crates/garage-core/), lets you
filter and inspect projects, and installs artifacts through the core engine.

## Clients

| Path                  | App                                                                                                              | Status |
| --------------------- | ---------------------------------------------------------------------------------------------------------------- | ------ |
| [`rune/`](rune/)      | Open Garage for macOS — native Rust/[Rune](https://github.com/anomalyco/rune) storefront (`garage-desktop`)       | active |

## Why standalone crates

Each desktop client is its own Cargo project outside the root workspace:
the Rune framework is pinned by git revision and compiles a full UI stack —
workspace-wide CI must stay free of that cost. The trade is deliberate: the
crate keeps its own `Cargo.lock` but still consumes `garage-core` by path
dependency.

## Packaging

`scripts/package-app.sh` inside each client builds the release binary,
assembles `OpenGarage.app`, ad-hoc signs it and writes a per-architecture
DMG plus sha256 under `target/dist/`. `ci-desktop-rune.yaml` runs it for
both Apple targets and uploads `open-garage-<target-triple>` artifacts,
which `ci-release.yaml` collects into the GitHub release the landing site's
`/downloads` page links to.

## Conventions

- Clients are thin shells — catalog parsing, install planning, downloads and
  device detection live in `garage-core`, never in the app.
- Branding comes from the canonical sources in
  [`assets/branding/`](../../../../assets/branding/) — regenerate icons with
  the crate's `generate-icon.sh`, never hand-edit them.
- No telemetry or analytics in any client.
