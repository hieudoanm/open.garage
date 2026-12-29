# 05 — Data model

## Catalog file

```ts
interface Catalog {
  schema: 1;
  /** Fleet metadata source */
  source: string;
  projects: CatalogProject[];
}
```

## Project entry

```ts
interface CatalogProject {
  /** Repository name, e.g. "open.drop" */
  slug: string;
  /** Display name */
  title: string;
  /** Current GitHub description, with the curated CSV as fallback */
  description: string;
  /** Project landing page or repository URL */
  url: string;
  /** GitHub repository URL */
  repo: string;
  /** Catalog grouping, e.g. "Utilities" or "Developer Tools" */
  section: string;
  /** Latest-release application artifacts */
  assets: CatalogAsset[];
}
```

## Asset entry

```ts
type AssetKind =
  | 'cli'
  | 'server'
  | 'desktop'
  | 'mobile'
  | 'browser'
  | 'extension'
  | 'model'
  | 'other';

interface CatalogAsset {
  /** Owning project slug */
  app: string;
  /** Display platform, e.g. "macOS", "Linux", "Browser" or "VS Code" */
  platform: string;
  /** Release asset filename */
  label: string;
  /** Size in bytes */
  size: number;
  /** Stable latest-release download URL */
  url: string;
  kind: AssetKind;
}
```

## Generation

`data/projects.csv` is the curated source for project ordering, titles and
sections. `scripts/sync-catalog.mjs` reconciles those rows with the current
public GitHub repositories, refreshes descriptions/homepages from GitHub, and
classifies assets from each repository's latest release. New public project
repositories are included even before they receive curated rows; profile and
site-infrastructure repositories are excluded.

The same generated JSON is written byte-for-byte to:

- `crates/garage-core/data/catalog.json` — embedded in the Rust clients
- `packages/landing/src/data/catalog.json` — imported by the static landing site

Checksum and signature files (`.sha256`, `.sig`, `SHA256SUMS`, ...) are release
verification metadata rather than installable application artifacts, so the
catalog omits them. Otherwise the generated files are build artifacts checked in
for reproducibility — edit `data/projects.csv` or the sync script, never the
output JSON.
