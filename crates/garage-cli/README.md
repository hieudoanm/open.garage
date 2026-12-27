# garage-cli — `garage`

Command line client for the Open Garage personal app store: browse the fleet
catalog, inspect release assets, download and install apps — plus an
interactive terminal UI.

## Install

```bash
# from the latest release (macOS app / native binary)
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.garage/master/scripts/install.sh | bash

# from a checkout
./scripts/install-local.sh --cli
```

## Usage

```bash
garage list                    # every project in the catalog
garage list csv                # filter by slug/title/description/section
garage list --kind cli         # only projects with CLI assets
garage assets open.csv         # release assets for one project
garage download open.csv       # download without installing
garage install open.csv        # download + install the best match
garage install open.csv --kind desktop --yes   # replace existing install
garage uninstall open.csv      # remove a detected CLI/desktop/mobile install
garage devices                 # connected Android/iOS devices
garage doctor                  # environment diagnostics
garage tui                     # interactive terminal UI
```

`list` and `assets` accept `--json` for scripting. Downloads land in
`~/.open.garage/downloads` unless `--output` (or `GARAGE_DOWNLOAD_DIR`) says
otherwise.

## Install behavior

- **cli/server** assets install as executable binaries into the user bin dir
- **desktop** assets install `.app` bundles into `/Applications` on macOS
- **mobile** assets push onto connected devices (`adb` / Xcode tooling)
- anything else — or a missing device — downloads the artifact and tells you
  exactly why it stopped there

`--yes` replaces an existing binary or app bundle; without it, existing
installations are left untouched. `uninstall` removes CLI/server binaries,
`.app` bundles/AppImages, or mobile packages when their installed identity is
detected; it never removes download-only browser/editor artifacts.

## Environment

| Variable | Effect |
| -------- | ------ |
| `GARAGE_HOME` | State root (default `~/.open.garage`) |
| `GARAGE_DOWNLOAD_DIR` | Download directory override |

## Architecture

Thin shell over [`garage-core`](../garage-core/) — the CLI owns argument
parsing, output formatting and progress rendering only. All catalog,
platform, download and install logic lives in the core crate and is shared
with the Rune desktop storefront.
