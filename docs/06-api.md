# 06 — Catalog generation interface

There is no runtime API. The only interface is the sync script contract:

```bash
node scripts/sync-catalog.mjs [--projects data/projects.csv] [--out file]
```

- Reads curated ordering/title/section metadata from `data/projects.csv`.
- Reconciles those rows with current public GitHub repositories.
- Reads descriptions, homepages and latest-release assets through the GitHub
  API. `GITHUB_TOKEN`, `GH_TOKEN` or an authenticated `gh` CLI session raises
  the rate limit; `--token` is also accepted.
- By default writes identical JSON to `crates/garage-core/data/catalog.json` and
  `packages/landing/src/data/catalog.json`. `--out` writes a single custom copy
  for inspection or testing.
- Exits non-zero when GitHub metadata cannot be read, so automation surfaces
  drift rather than shipping a partial catalog.

The Rust core embeds its copy at compile time. The landing package imports its
copy at build time; TypeScript types in
`packages/landing/src/components/routes/downloads/catalog.ts` mirror
`docs/05-data-model.md`.
