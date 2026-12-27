# AGENTS.md — packages/apps/desktop/rune

Native desktop storefront (`garage-desktop`) for the open.garage fleet catalog,
built with Rune + rune-kit. Thin controller over `crates/garage-core`.

## Structure

- `src/main.rs` — app entry: `AppSpec`, theme resolution, state init.
- `src/state.rs` — `State` (query/filter/selection/status/detected host), `KindFilter`,
  `ThemeMode`.
- `src/control.rs` — headless-testable logic: catalog filtering, selection
  stepping, install dispatch into `garage-core`, size formatting.
- `src/view.rs` — the Rune view tree: header, search toolbar, project list,
  detail pane with host-compatibility badges and per-asset install/download
  cards.
- `src/theme.rs` — Linear-style palette via rune-kit (shared shape with
  sibling rune apps).
- `tests/` — headless integration tests over control/state logic.
- `scripts/` — `generate-icon.sh` (branding → `assets/OpenGarage.icns`),
  `package-app.sh` (release build → `.app` + per-arch DMG).
- `e2e/` — screenshot capture harness (`RUNE_THEME=light|dark`).

## Conventions

- **Thin-shell rule** — catalog parsing, install planning, downloads,
  platform detection and device detection live in `garage-core`. Never
  reimplement them here; wire UI events to core calls. The GUI only renders
  `host_summary()`/`compatible_host()` results.
- **Standalone crate** — excluded from the root workspace because Rune is
  pinned by git revision; carries its own `Cargo.lock`. It still depends on
  `garage-core` by path.
- Keep all non-UI logic in `control.rs`/`state.rs` so `tests/` can exercise it
  without a display.
- Downloads, installs and uninstalls must run off the UI thread: control
  dispatch uses a worker and lands the result with `AppHandle::update_if`.
  Handle-less headless tests may use the synchronous fallback.
- Install buttons are reserved for core-reported directly installable artifacts
  with any required mobile device connected. Every artifact with a URL gets a
  separate Download button.
- The glyph in `view.rs` is the canonical phosphor `PiGarage` path — same
  source as `assets/branding/svg/`, keep them in sync.
- macOS-only packaging; Linux/Windows builds run but ship unpackaged.

## Validation

`cargo fmt -- --check` + `cargo clippy --all-targets -- -D warnings` +
`cargo test` — all green before committing.
