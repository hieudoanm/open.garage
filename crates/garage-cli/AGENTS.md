# AGENTS.md — garage-cli

The `garage` binary — thin shell over `garage-core`. Read before editing.

## Layout

- `src/main.rs` — clap definitions, subcommand dispatch, output formatting,
  the download-progress printer
- `src/tui/` — the interactive terminal UI (`garage tui`)

## Invariants

- **Thin shell, always.** Catalog queries, platform matching, install
  planning and execution belong to `garage-core`. If logic here could be
  useful to the desktop app, it is in the wrong crate — move it down.
- **Machine-readable output stays stable.** `--json` output is the
  serde-serialized core model — never reshape it ad hoc; evolve the model in
  `garage-core` instead.
- **Progress goes to stderr, data to stdout.** Scripts pipe stdout; the
  progress printer and diagnostics must never contaminate it.
- **Errors are user sentences.** Core errors surface through
  `.map_err(|error| error.to_string())` and print plainly — no debug
  formatting, no panics for missing apps or unknown asset kinds.
- **Non-destructive by default.** Replacing an installed binary or `.app`
  requires `--yes`; uninstalling requires the explicit `uninstall` command or
  TUI key, never a side effect of another operation.
- **Install/download separation.** `install` is only for artifacts core
  reports as directly installable on this machine; every artifact remains
  downloadable through `download` or the TUI `d` key.
- **The TUI is a view.** It reads through the same core API as the
  subcommands — no parallel catalog access, no duplicated filtering logic.

## Validation

```bash
cargo test -p garage-cli
cargo clippy -p garage-cli --all-targets -- -D warnings
cargo fmt --all -- --check
```

Behavioral coverage lives primarily in `garage-core`'s integration tests;
test here only what the shell owns — argument parsing, kind parsing, output
shape.
