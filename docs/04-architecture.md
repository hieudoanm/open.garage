# 04 — Architecture

## Shape

A Rust workspace and static landing site sharing one generated catalog:

```text
data/projects.csv ──┐
                    ├──► scripts/sync-catalog.mjs ──► catalog.json
fleet repositories ──┘                                   │
              ┌──────────────────────────────────────────┤
              │                                          │
     crates/garage-core                         packages/landing
     (embedded catalog)                         (static export)
              │                                          │
     CLI / TUI / Rune desktop                    out/ → GitHub Pages
```

- **`data/projects.csv`** — curated project order, display titles and sections.
- **`scripts/sync-catalog.mjs`** — reconciles curated metadata with current
  GitHub repository metadata and latest-release assets.
- **`crates/garage-core`** — embeds the catalog at compile time and exposes it
  to the CLI, TUI and Rune desktop storefront.
- **`packages/landing`** — Next.js 16, `output: "export"`, prerenders every
  route at build time. Catalog data is embedded in the static HTML/JS bundle;
  filtering happens client-side.

## Key decisions

- **Static over dynamic.** The fleet changes slowly; a build-time catalog is
  simpler, faster and more reliable than any runtime API.
- **Generated over handwritten.** Descriptions, repository links and release
  assets drift when copied by hand; the sync script treats source repos as the
  single source of truth, with CSV only for presentation curation.
- **Offline clients.** The Rust catalog is embedded at compile time, so the CLI,
  TUI and desktop storefront can browse metadata without a runtime API.
  Downloads still use the release URLs explicitly.
