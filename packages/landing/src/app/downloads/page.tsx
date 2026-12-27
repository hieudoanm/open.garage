import type { Metadata } from 'next';
import type { FC } from 'react';
import {
  PiBrowser,
  PiDesktop,
  PiDeviceMobile,
  PiPackage,
  PiPuzzlePiece,
  PiTerminal,
} from 'react-icons/pi';
import type { IconType } from 'react-icons';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type {
  DownloadCell,
  DownloadSection,
} from '@/components/templates/DownloadsTemplate';
import {
  assetsOfKind,
  formatSize,
  projectsWithKind,
  type AssetKind,
  type CatalogProject,
} from '@/components/routes/downloads/catalog';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download CLI binaries, desktop apps, mobile apps, browser extensions and editor extensions from the open.garage catalog.',
  alternates: { canonical: '/downloads/' },
};

const sectionMeta: Array<[AssetKind, string, IconType]> = [
  ['desktop', 'Desktop', PiDesktop],
  ['cli', 'Command line', PiTerminal],
  ['mobile', 'Mobile', PiDeviceMobile],
  ['browser', 'Browser extensions', PiBrowser],
  ['extension', 'Editor extensions', PiPuzzlePiece],
  ['other', 'Other artifacts', PiPackage],
];

const action = (kind: AssetKind, slug: string): string =>
  kind === 'desktop' || kind === 'cli' || kind === 'mobile'
    ? `garage install ${slug} --kind ${kind}`
    : `garage download ${slug} --kind ${kind}`;

const cell = (
  project: CatalogProject,
  kind: AssetKind,
  icon: IconType
): DownloadCell => ({
  name: project.slug,
  icon,
  desc: project.description,
  command: action(kind, project.slug),
  assets: [
    { label: 'Repository', href: project.repo },
    { label: 'Releases', href: `${project.repo}/releases` },
    ...assetsOfKind(project, kind).map((asset) => ({
      label: `${asset.label} · ${formatSize(asset.size)}`,
      href: asset.url,
    })),
  ],
});

const sections: DownloadSection[] = sectionMeta
  .map(([kind, title, icon]) => ({
    title,
    icon,
    dropdown: true,
    cols: 'sm:grid-cols-2 lg:grid-cols-3',
    cells: projectsWithKind(kind).map((project) => cell(project, kind, icon)),
  }))
  .filter((section) => section.cells.length > 0);

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download the fleet"
    tagline="Every project, repository and release asset migrated into open.garage — install locally with the garage CLI, or download artifacts directly."
    sections={sections}
    panels={[
      {
        icon: PiTerminal,
        title: 'How installing works',
        body: (
          <>
            The garage CLI picks the asset matching your operating system and
            architecture. CLI and desktop apps install on this machine; mobile
            packages install only when a phone is connected through adb or
            devicectl. Browser extensions, editor extensions and other artifacts
            are downloaded without being executed.
          </>
        ),
        command: `garage install open.colors --kind cli
garage install mars --kind desktop
garage install open.deck --kind mobile`,
      },
    ]}
  />
);

export default Downloads;
