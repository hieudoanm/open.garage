import catalogJson from '@/data/catalog.json';

export type AssetKind =
  | 'cli'
  | 'server'
  | 'desktop'
  | 'mobile'
  | 'browser'
  | 'extension'
  | 'model'
  | 'other';

export interface CatalogAsset {
  app: string;
  platform: string;
  label: string;
  size: number;
  url: string;
  kind: AssetKind;
}

export interface CatalogProject {
  slug: string;
  title: string;
  description: string;
  url: string;
  repo: string;
  section: string;
  assets: CatalogAsset[];
}

export interface Catalog {
  schema: number;
  source: string;
  projects: CatalogProject[];
}

export const CATALOG: Catalog = catalogJson as Catalog;

export const projectsWithKind = (kind: AssetKind): CatalogProject[] =>
  CATALOG.projects.filter((project) =>
    project.assets.some((asset) => asset.kind === kind)
  );

export const assetsOfKind = (
  project: CatalogProject,
  kind: AssetKind
): CatalogAsset[] => project.assets.filter((asset) => asset.kind === kind);

export const formatSize = (bytes: number): string => {
  if (bytes < 1024) return `${bytes} B`;
  const units = ['KB', 'MB', 'GB'];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(value >= 10 ? 0 : 1)} ${units[unit]}`;
};
