# packages/apps — Open Garage client applications

Native Open Garage clients, organized by platform. Every app is a thin shell
over the shared catalog and install engine in
[`crates/garage-core`](../../crates/garage-core/) — catalog parsing, install
planning, downloads and platform detection live in the core crate, never in
the clients.

## Platforms

| Path                            | App                                                                                                                        | Status |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------ |
| [`desktop/rune`](desktop/rune/) | Open Garage for macOS — native Rust/[Rune](https://github.com/anomalyco/rune) storefront: browse the fleet, filter, install | active |

Future platforms slot in as sibling directories — `apps/mobile/…`,
`apps/desktop/<toolkit>/` — without touching the core engine.

## Conventions

- Apps consume `garage-core` by path dependency; the catalog schema and
  install behavior are the single source of truth.
- Desktop packaging artifacts (`.app` bundles, DMGs, checksums) are built by
  each app's own `scripts/package-app.sh`.
- Branding comes from the canonical sources in
  [`assets/branding/`](../../../assets/branding/) — never hand-edit generated
  icons.
- No telemetry or analytics in any client.

## See also

- [`crates/`](../../crates/) — the shared Rust workspace (`garage-core`,
  `garage-cli`)
- [`docs/04-architecture.md`](../../../docs/04-architecture.md) — how apps,
  crates and the storefront fit together
- [`packages/landing/`](../landing/) — the static storefront site
