# AGENTS.md — open.garage

Open Garage is a Rust workspace implementing a personal app-store catalog,
CLI, ratatui TUI and standalone Rune desktop application.

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cd packages/apps/desktop/rune && cargo test
```

## Conventions

- `garage-core` owns catalog parsing, asset selection, downloads, device
  detection and install mechanics. CLI/TUI/GUI only orchestrate it.
- Rust dependency versions are pinned exactly in the root workspace.
- User state belongs under `~/.open.garage`; binaries install to
  `~/.local/bin` unless `GARAGE_BIN_DIR` is set.
- Network operations and installs must not run on UI threads.
- Do not execute downloaded artifacts except platform installer actions needed
  to install a user-selected app.
