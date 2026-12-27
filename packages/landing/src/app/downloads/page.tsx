import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppWindow,
  PiChartBar,
  PiCube,
  PiDesktop,
  PiFileCsv,
  PiFolderOpen,
  PiGauge,
  PiGitBranch,
  PiMicrophone,
  PiNote,
  PiTerminal,
  PiVectorTwo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download the fleet — desktop apps and command-line tools from the open.* family, each with a one-line install script or direct release downloads.',
  alternates: { canonical: '/downloads/' },
};

const repo = (slug: string) => `https://github.com/hieudoanm/${slug}`;
const releases = (slug: string) => `${repo(slug)}/releases`;
const install = (slug: string) =>
  `curl -fsSL ${repo(slug)}/raw/master/scripts/install.sh | bash`;

const cell = (
  slug: string,
  name: string,
  icon: DownloadCell['icon'],
  desc: string
): DownloadCell => ({
  name,
  icon,
  desc,
  command: install(slug),
  assets: [
    { label: 'Releases', href: releases(slug) },
    { label: 'GitHub', href: repo(slug) },
  ],
});

const DESKTOP: DownloadCell[] = [
  cell(
    'open.drop',
    'open.drop',
    PiFolderOpen,
    'LAN file transfer — drag files onto the window, pair devices with a QR code.'
  ),
  cell(
    'open.system',
    'open.system',
    PiGauge,
    'Native macOS system-information app — CPU, memory, disks, network, battery.'
  ),
  cell(
    'open.csv',
    'open.csv',
    PiFileCsv,
    'Fast CSV viewer and editor for large files.'
  ),
  cell(
    'open.md',
    'open.md',
    PiNote,
    'Markdown editor and preview with a native desktop build.'
  ),
  cell(
    'open.colors',
    'open.colors',
    PiAppWindow,
    'Color palette exploration and generation.'
  ),
  cell(
    'open.pokers',
    'open.pokers',
    PiCube,
    'Poker analysis and simulation tools.'
  ),
];

const CLI: DownloadCell[] = [
  cell(
    'open.voice',
    'open.voice',
    PiMicrophone,
    'Local-first language identification, transcription and dictation.'
  ),
  cell(
    'open.vectors',
    'open.vectors',
    PiVectorTwo,
    'Image-to-SVG tracer — Rust core, CLI, editor and browser extensions.'
  ),
  cell(
    'open.cv',
    'open.cv',
    PiTerminal,
    'CV/résumé tooling from the command line.'
  ),
  cell('open.api', 'open.api', PiGitBranch, 'API exploration and testing CLI.'),
  cell(
    'open.swiss.manager',
    'open.swiss.manager',
    PiChartBar,
    'Swiss-system tournament manager.'
  ),
  cell(
    'omni',
    'omni',
    PiCube,
    'A fleet of small single-purpose CLI utilities.'
  ),
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download the fleet"
    tagline="Desktop apps and command-line tools — every one installs with a single curl line, or grab release artifacts directly."
    sections={[
      { icon: PiDesktop, title: 'Desktop', cells: DESKTOP },
      { icon: PiTerminal, title: 'Command line', cells: CLI },
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'How installing works',
        body: (
          <>
            Each app ships a plain-bash install script in its repository. The
            script detects your platform, downloads the matching release build,
            or builds from source when no artifact matches. Read the script
            first — it is short, and you should know what you run.
          </>
        ),
        command: install('open.voice'),
      },
    ]}
  />
);

export default Downloads;
