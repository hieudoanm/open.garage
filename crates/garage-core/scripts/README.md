# garage-core scripts

The catalog generator lives at the repository root as `scripts/sync-catalog.mjs`
so it can write both the embedded Rust catalog and the landing-site copy. This
directory keeps only a compatibility entry point; run the canonical command from
the repository root instead:

```bash
make catalog
```
