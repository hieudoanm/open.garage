# 08 — Deployment

- **CI** — `.github/workflows/ci-landing.yaml`: install → typecheck → lint →
  coverage → build on every push/PR touching the landing package.
- **Pages** — the same workflow deploys `packages/landing/out/` to GitHub
  Pages via Actions; the site lives at
  `https://hieudoanm.github.io/open.garage/` with `basePath: "/open.garage"`.
- **Catalog refresh** — run `make catalog` and commit the regenerated catalog
  when fleet projects are added, renamed or re-described. A stale catalog is
  a defect, not a feature.
