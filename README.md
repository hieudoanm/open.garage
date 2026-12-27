<p align="center">
  <img src="assets/branding/png/og.png" alt="open.garage" width="600" />
</p>

<h1 align="center">open.garage</h1>

<p align="center">
  The app store for hieudoanm's projects — browse every <code>open.*</code> and
  <code>companion.*</code> app, read what it does, and install it in one copy-paste.
</p>

<p align="center">
  <a href="https://hieudoanm.github.io/open.garage/">Storefront</a> ·
  <a href="docs/README.md">Docs</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

## What it is

A static catalog of every project in the fleet: CLI tools, desktop apps,
browser extensions and web apps. Each app page carries its description,
screenshots, install command and download links — the metadata is synced from
the source repositories by `scripts/sync-catalog.mjs`, so the store never
drifts from what actually ships.

## Structure

```text
open.garage/
├── packages/
│   └── landing/        # Next.js 16 static-export storefront → GitHub Pages
├── assets/             # canonical branding SVGs + generated PNGs
├── docs/               # numbered product/engineering specification
└── scripts/            # catalog sync + install helpers
```

## Commands

```bash
pnpm install
pnpm dev              # storefront on :3000
pnpm build            # static export → packages/landing/out/
pnpm typecheck
pnpm lint
pnpm test
make catalog          # refresh the app catalog from the fleet
make assets           # regenerate + sync branding into public/
```

## License

MIT — see [LICENSE](LICENSE).
