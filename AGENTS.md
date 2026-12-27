# AGENTS.md — open.garage

The app store for hieudoanm's projects: a static Next.js storefront cataloging
every `open.*` / `companion.*` application with install commands, download
links and screenshots.

## Structure

- `packages/landing/` — Next.js 16 static-export storefront, deployed to
  GitHub Pages at `https://hieudoanm.github.io/open.garage/`
  (`basePath: "/open.garage"`). The only workspace package.
- `assets/` — canonical branding SVGs (`PiGarage` phosphor glyph) + generated
  PNGs; `sync-assets.sh` copies them into the landing `public/`.
- `docs/` — numbered product/engineering specification.
- `scripts/` — `sync-catalog.mjs` regenerates the app catalog from fleet
  metadata; install helpers.

## Commands

```bash
pnpm install
pnpm --filter @open.garage/landing typecheck
pnpm --filter @open.garage/landing lint
pnpm --filter @open.garage/landing test:coverage   # 80% thresholds enforced
pnpm --filter @open.garage/landing build           # static export → out/
node scripts/sync-catalog.mjs                      # refresh app catalog
make check                                          # all landing gates
```

## Conventions

- Keep `output: "export"` enabled; production `basePath` is `/open.garage`.
- Landing molecules (`Navbar`, `Hero`, `Features`, `CTA`, `Footer`,
  `SectionHead`, `Terminal`, `ThemeToggle`, `Reveal`) are byte-identical
  across the fleet — never fork them; pass content via props.
- Themes are `open-garage-light` / `open-garage-dark` via DaisyUI; Inter via
  `next/font`.
- The catalog is generated data: edit `scripts/sync-catalog.mjs` or the
  per-repo sources of truth, never the generated output by hand.
- Coverage thresholds are 80% on statements/branches/functions/lines —
  enforced in `vitest.config.mts` and CI.
- Tests live in colocated `__tests__/` folders.
- No analytics, telemetry or external network calls at runtime; the store is
  a fully static site.

## Validation

`pnpm typecheck` + `pnpm lint` + `pnpm test:coverage` + `pnpm build` green in
`packages/landing`; `pnpm format:check` clean.
