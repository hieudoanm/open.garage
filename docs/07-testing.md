# 07 — Testing strategy

- **Unit/component tests** — vitest + Testing Library in jsdom, colocated in
  `__tests__/` folders. Pages, molecules, catalog helpers and filtering logic.
- **Coverage gates** — 80% minimum on statements/branches/functions/lines,
  enforced in `vitest.config.mts` and CI.
- **Screenshot tests** — `e2e/screenshots.mjs` captures key routes with
  scroll-settling so reveal animations render; captures committed for visual
  review.
- **Static-export validation** — CI builds the export and verifies expected
  routes exist in `out/`.
- **Catalog validation** — the sync script validates required fields per entry
  and fails on schema violations.
