# @open.garage/landing

Next.js 16 static-export storefront for
[open.garage](https://github.com/hieudoanm/open.garage) — the app store for
hieudoanm's projects, deployed to GitHub Pages at
`https://hieudoanm.github.io/open.garage/`.

## Commands

```bash
pnpm dev              # dev server on :3000
pnpm build            # static export → out/
pnpm typecheck
pnpm lint
pnpm test:coverage    # vitest, 80% thresholds enforced
pnpm e2e:screenshots  # recapture screenshots/ from the built export
```

## Routes

- `/` — storefront home: hero with catalog preview, features, install terminal,
  FAQ, CTA
- `/downloads/` — the fleet catalog: desktop apps and command-line tools with
  install one-liners, release and repository links

See [AGENTS.md](AGENTS.md) for structure and conventions.
