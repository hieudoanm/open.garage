# scripts

Fleet-catalog maintenance scripts for open.garage.

| Script | Purpose |
| --- | --- |
| `sync-catalog.mjs` | Regenerate `packages/landing/src/data/catalog.json` from the fleet's GitHub metadata. Run via `make catalog`. Set `GITHUB_TOKEN` to raise the API rate limit. |

The catalog is generated data — edit this script or the source repositories,
never the output file.
