# Release process

open.garage is a static storefront — there are no binaries to release.
"Shipping" means deploying the landing export to GitHub Pages.

## Continuous deployment

Every push to `master` that touches the landing package runs
`ci-landing.yaml`: typecheck → lint → coverage → build → deploy to Pages.

## Catalog updates

When fleet projects are added, renamed or re-described:

```bash
make catalog   # regenerates packages/landing/src/data/catalog.json
```

Commit the regenerated catalog with a conventional commit
(`chore(catalog): sync fleet metadata`) — the deploy follows automatically.
