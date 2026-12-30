# scripts

Helper scripts for `open.garage`. Run from the repository root unless noted otherwise.

## `install-local.sh`

Build and install Open Garage from this checkout.

## `install.sh`

Download and install the prebuilt artifacts from the latest GitHub Release (`curl | sh`-style installer).

## `release.sh`

Dispatch the CI / Release workflow for a tag (default: latest).

## `sync-catalog.mjs`

Regenerate the Open Garage catalog from curated project metadata, public GitHub repository metadata and latest-release assets. Set `GITHUB_TOKEN`/`GH_TOKEN` to raise the API rate limit.
