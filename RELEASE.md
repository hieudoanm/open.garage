# Open Garage — latest build

The rolling [`latest`](https://github.com/hieudoanm/open.garage/releases/tag/latest)
release carries the native **Open Garage desktop app** artifacts built by
`ci-cross-rune.yaml`, each with a SHA-256 checksum sidecar.

The fastest way in is the CLI installer — it downloads the correct binary for
your platform and installs it to `~/.local/bin`:

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.garage/master/scripts/install.sh | bash
```

The web storefront at
[hieudoanm.github.io/open.garage](https://hieudoanm.github.io/open.garage/)
always reflects `master` — it deploys continuously, no release needed.
