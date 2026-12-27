# 04 — Architecture

## Shape

A single-package static site with a generation step:

```text
fleet repositories ──► scripts/sync-catalog.mjs ──► catalog.json
                                                           │
                              packages/landing (Next.js static export)
                                                           │
                                                    out/ → GitHub Pages
```

- **`scripts/sync-catalog.mjs`** — reads fleet metadata (GitHub API or local
  checkouts) and emits the catalog consumed at build time.
- **`packages/landing`** — Next.js 16, `output: "export"`, prerenders every
  route at build time. Catalog data is embedded in the static HTML/JS bundle;
  filtering happens client-side.

## Key decisions

- **Static over dynamic.** The fleet changes slowly; a build-time catalog is
  simpler, faster and more reliable than any runtime API.
- **Generated over handwritten.** Descriptions and install commands drift when
  copied by hand; the sync script treats source repos as the single source of
  truth.
- **One package.** There is nothing else to the product — no API, no
  backend — so the repo is a pnpm workspace with a single landing package.
