# Open Garage

Open Garage is a personal app store for Hieu Doan's public projects. One
catalog — every project, every platform, every release artifact — exposed
through three interfaces:

- **`garage`** — the command-line installer
- **`garage tui`** — an interactive terminal browser
- **Open Garage** — a native desktop app (macOS, Windows, Linux)
- **[hieudoanm.github.io/open.garage](https://hieudoanm.github.io/open.garage/)** — the web storefront

## Get the CLI

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.garage/master/scripts/install.sh | bash
```

## Use it

```bash
garage list                    # every project in the catalog
garage list --kind cli         # only projects with CLI assets
garage assets open.csv         # release assets for one project
garage download open.csv       # download the best compatible artifact
garage install open.csv        # download + install the best direct match
garage uninstall open.csv      # remove a detected install
garage devices                 # connected Android/iOS devices
garage doctor                  # environment diagnostics
garage tui                     # browse the catalog interactively
```

The installer knows what your machine can run: CLI and server binaries land in
`~/.local/bin`, desktop apps in `/Applications` (or `~/Applications`), Android
packages through `adb` and iOS packages through `xcrun devicectl` — only when a
device is actually connected. Artifacts that cannot be installed unattended
(native installer packages, browser extensions, archives for other platforms)
are offered as plain downloads instead, and anything installed can be
uninstalled again once detected.

## License

[MIT](LICENSE)
