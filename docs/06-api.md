# 06 — Catalog generation interface

There is no runtime API. The only interface is the sync script contract:

```bash
node scripts/sync-catalog.mjs [--local <path>] [--out <file>]
```

- Reads the fleet's GitHub metadata (or local checkouts with `--local`).
- Emits `packages/landing/src/data/catalog.json` (or `--out`).
- Exits non-zero when a source cannot be read, so CI surfaces drift rather
  than shipping a partial catalog.

The landing package imports the catalog at build time; TypeScript types in
`packages/landing/src/lib/catalog.ts` mirror `docs/05-data-model.md`.
