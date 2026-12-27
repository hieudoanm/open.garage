# 02 — Features

## Catalog grid

Card per app: glyph/logo, name, one-line tagline, category chip. Sorted by
category, then alphabetically.

## App detail

Per-app section or page: full description, screenshots, feature list, install
terminal (copyable), download links, repository and documentation links.

## Install terminal

Each app exposes its canonical install one-liner:

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/<repo>/master/scripts/install.sh | bash
```

## Search and filter

Client-side filtering by name/tagline and category chips. No server round
trips — the catalog ships in the static bundle.

## Freshness signal

The catalog carries a generation timestamp and per-app version/commit
information where the source repo exposes it.
