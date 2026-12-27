# scripts

Repository maintenance and installation scripts for open.garage.

| Script | Purpose |
| --- | --- |
| `install.sh` | Install Open Garage from the latest GitHub release — macOS `.app` by default, `--binary` for the native storefront, `--cli` to build the CLI from source. |
| `install-local.sh` | Build and install from this checkout — `--app`, `--binary` or `--cli`. |
| `release.sh` | Dispatch the `ci-release.yaml` workflow for a tag (default `latest`). |
| `sync-catalog.mjs` | Regenerate `packages/landing/src/data/catalog.json` from the fleet's GitHub metadata. Run via `make catalog`. Set `GITHUB_TOKEN` to raise the API rate limit. |

The catalog is generated data — edit the sync script or the source
repositories, never the output file.
