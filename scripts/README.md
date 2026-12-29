# scripts

Repository maintenance and installation scripts for open.garage.

| Script             | Purpose                                                                                                                                                                                                                                                        |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `install.sh`       | Install Open Garage from the latest GitHub release — macOS `.app` by default, `--binary` for the native storefront, `--cli` to build the CLI from source.                                                                                                      |
| `install-local.sh` | Build and install from this checkout — `--app`, `--binary` or `--cli`.                                                                                                                                                                                         |
| `release.sh`       | Dispatch the `ci-release.yaml` workflow for a tag (default `latest`).                                                                                                                                                                                          |
| `sync-catalog.mjs` | Regenerate the embedded Rust and landing `catalog.json` files from `data/projects.csv`, current GitHub repository metadata and latest-release assets. Run via `make catalog`; uses `GITHUB_TOKEN`, `GH_TOKEN` or an authenticated `gh` session when available. |

The catalog is generated data — edit `data/projects.csv`, the sync script or the
source repositories, never the output files.
