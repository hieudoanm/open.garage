# AGENTS.md — garage-core

Shared engine for every Open Garage client. The invariants here protect both
the CLI and the Rune desktop app — read before editing.

## Layout

| File | Owns |
| ---- | ---- |
| `src/model.rs` | `Catalog`/`Project`/`Asset`/`AssetKind` — the serialized schema |
| `src/catalog.rs` | Embedded catalog access (`include_str!` + `OnceLock`) and filtering |
| `src/platform.rs` | Host OS/arch detection and asset-name matching |
| `src/download.rs` | `GARAGE_HOME` resolution, streaming downloads, safe filenames |
| `src/install.rs` | Install planning (`plan_install`) and execution per asset kind |
| `src/installation.rs` | Installation registry, detection and uninstall execution |
| `src/device.rs` | Android/iOS device detection via external tools |
| `src/error.rs` | `GarageError`/`Result` |
| `data/catalog.json` | Generated catalog snapshot — never hand-edit |
| `tests/` | Integration tests against the real embedded catalog |

## Invariants

- **The catalog is embedded, offline and generated.** `data/catalog.json`
  comes from `scripts/sync-catalog.mjs` output (copied/regenerated
  deliberately). Schema changes are additive-only: `model.rs` is the
  deserialization contract for a file other tooling produces.
- **Public API is additive-only.** `lib.rs` re-exports exactly what clients
  use — removing or renaming a re-export breaks the CLI and the desktop app
  in one commit. Add new items alongside.
- **No panics on the install path.** Users run installs against partial
  downloads, missing devices and read-only `/Applications` — every failure is
  a typed `GarageError`, never an `unwrap`.
- **Install honesty.** `install` means unattended installation with an
  immediately usable result. Incompatible hosts, manual/native installer
  packages, archives, non-installable kinds and missing mobile devices are
  typed errors before download — clients must offer those artifacts through
  the separate download path instead.
- **Uninstall precision.** Never guess a mobile package/bundle identifier.
  Use the registry or identity extracted from the artifact; local uninstalls
  must target the deterministic install path.
- **Streaming, not buffering.** Assets are multi-hundred-megabyte binaries;
  downloads stream to disk with progress callbacks `(done, total)`.
- **External tools are optional.** `adb`, Xcode tools and friends are
  detected, not required — their absence is a typed install error, while the
  independent download path remains available.
- **Filenames are sanitized.** Asset labels become filesystem names through
  `safe_name` — keep the allowlist conservative.

## Testing

Integration tests in `tests/` run against the real embedded catalog — when
the snapshot regenerates, expectations about specific projects may need
updating. Keep host-dependent behavior (device detection, actual installs)
behind the pure planning functions so tests stay hermetic.

## Validation

```bash
cargo test -p garage-core
cargo clippy -p garage-core --all-targets -- -D warnings
cargo fmt --all -- --check
```
