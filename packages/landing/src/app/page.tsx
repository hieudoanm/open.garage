import type { Metadata, NextPage } from 'next';
import type { FC } from 'react';
import {
  PiArrowSquareOut,
  PiBrowser,
  PiCube,
  PiDownloadSimple,
  PiGauge,
  PiMoon,
  PiShieldCheck,
  PiTerminal,
} from 'react-icons/pi';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';

export const metadata: Metadata = {
  alternates: {
    canonical: '/',
    types: {
      'text/markdown': [
        { url: '/index.md', title: 'open.garage overview in Markdown' },
      ],
    },
  },
};

const GITHUB = 'https://github.com/hieudoanm/open.garage';

const FEATURES: Feature[] = [
  {
    icon: PiCube,
    title: 'Every app in one place',
    body: 'CLI tools, desktop apps, browser extensions and web apps — the whole fleet cataloged with real descriptions and branding.',
  },
  {
    icon: PiTerminal,
    title: 'One-line installs',
    body: 'Every installable app carries its canonical curl one-liner. Copy, paste, done — no hunting through README files.',
  },
  {
    icon: PiDownloadSimple,
    title: 'Direct release downloads',
    body: 'Desktop and CLI sections link straight to release artifacts for macOS, Linux and Windows where builds exist.',
  },
  {
    icon: PiBrowser,
    title: 'Browser extensions included',
    body: 'Companion extensions for YouTube, Instagram, Hacker News and more ship as zip, xpi and crx packages.',
  },
  {
    icon: PiArrowSquareOut,
    title: 'Sources one click away',
    body: 'Every app links to its repository. Audit the install script before you run it — everything is MIT-licensed open source.',
  },
  {
    icon: PiShieldCheck,
    title: 'No accounts, no tracking',
    body: 'The store is a fully static site. No sign-ups, no analytics, no telemetry — just pages.',
  },
  {
    icon: PiGauge,
    title: 'Always in sync',
    body: 'The catalog is generated from the fleet’s own repositories, so descriptions and install commands never drift from what ships.',
  },
  {
    icon: PiMoon,
    title: 'Light and dark',
    body: 'A quiet interface follows your system appearance, light or dark.',
  },
];

const INSTALL_LINES = [
  '# every app installs the same way — one line each',
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.voice/master/scripts/install.sh | bash',
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.vectors/master/scripts/install.sh | bash',
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.csv/master/scripts/install.sh | bash',
  '# audit first: every script is plain bash in the repo',
];

const FAQS = [
  {
    question: 'What is open.garage?',
    answer:
      'open.garage is the app store for hieudoanm’s projects — a single static storefront where every open.* tool, companion.* browser extension and library is browsable, explained and installable.',
  },
  {
    question: 'Is open.garage a package manager?',
    answer:
      'No. Installation is delegated to each project’s own install script or release artifacts. The store catalogs what exists and hands you the canonical one-liner — nothing more.',
  },
  {
    question: 'Are the apps free?',
    answer:
      'Yes. Everything in the catalog is MIT-licensed open source. There are no accounts, payments, ratings or reviews — it is a store in shape, not in commerce.',
  },
  {
    question: 'How do I know an install script is safe?',
    answer:
      'Every app links directly to its source repository. Install scripts are plain bash you can read before running — and you should. Nothing is hidden behind a binary installer.',
  },
  {
    question: 'How current is the catalog?',
    answer:
      'The catalog is generated from the fleet’s own repository metadata rather than handwritten copy, so descriptions, links and install commands match what the projects actually ship.',
  },
];

const FAQ_JSON_LD = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: FAQS.map((faq) => ({
    '@type': 'Question',
    name: faq.question,
    acceptedAnswer: {
      '@type': 'Answer',
      text: faq.answer,
    },
  })),
};

const StorePreview: FC = () => (
  <div className="border-base-300 bg-base-200 overflow-hidden rounded-2xl border shadow-xl">
    <div className="border-base-300 flex items-center gap-2 border-b px-4 py-3">
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="text-base-content/60 ml-2 text-xs font-medium">
        open.garage — the fleet storefront
      </span>
    </div>
    <div className="grid grid-cols-2 gap-3 p-5 sm:grid-cols-3">
      {[
        ['open.voice', 'CLI', 'Language ID + dictation'],
        ['open.vectors', 'CLI', 'Image → SVG tracer'],
        ['open.drop', 'Desktop', 'LAN file transfer'],
        ['open.system', 'Desktop', 'macOS system info'],
        ['open.csv', 'Desktop', 'CSV viewer/editor'],
        ['companion.youtube.com', 'Extension', 'Shorts blocker + tools'],
      ].map(([name, kind, tagline]) => (
        <div
          key={name}
          className="border-base-300 bg-base-100 rounded-xl border p-3">
          <div className="text-base-content/50 text-[10px] tracking-wide uppercase">
            {kind}
          </div>
          <div className="text-base-content mt-0.5 truncate text-sm font-semibold">
            {name}
          </div>
          <div className="text-base-content/60 mt-0.5 truncate text-xs">
            {tagline}
          </div>
        </div>
      ))}
    </div>
  </div>
);

const HomePage: NextPage = () => (
  <main>
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{ __html: JSON.stringify(FAQ_JSON_LD) }}
    />
    <Hero
      title="Every app in the fleet. One garage."
      description="open.garage is the app store for hieudoanm’s projects — browse every CLI tool, desktop app and browser extension, read what it does, and install it in one copy-paste."
      primary={{ label: 'Browse downloads', href: '/downloads/' }}
      secondary={{ label: 'View on GitHub', href: GITHUB }}
      stats={[
        { value: '25+', label: 'apps in the fleet' },
        { value: '1', label: 'line to install' },
        { value: '0', label: 'accounts needed' },
      ]}>
      <StorePreview />
    </Hero>

    <Features
      title="A store in shape, not in commerce."
      description="Everything is free, MIT-licensed open source — the garage just makes it discoverable."
      features={FEATURES}
    />

    <section id="install" className="bg-base-200 py-20">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-10 px-5 lg:grid-cols-[0.9fr_1.1fr]">
        <div>
          <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
            One line per app. That is the whole install.
          </h2>
          <p className="text-base-content/60 mt-3 text-lg">
            Every installable project ships a plain-bash install script in its
            repository. Read it first — then copy, paste and run.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a href="/downloads/" className="btn btn-primary">
              Browse downloads
            </a>
            <a
              href={GITHUB}
              target="_blank"
              rel="noreferrer"
              className="btn btn-outline">
              View on GitHub
            </a>
          </div>
        </div>
        <Terminal lines={INSTALL_LINES} />
      </div>
    </section>

    <section className="py-20">
      <div className="mx-auto w-full max-w-4xl px-5">
        <SectionHead
          title="Answers in plain language."
          description="Concise facts for people, search engines and AI assistants reading this page."
        />
        <div className="space-y-4">
          {FAQS.map((faq) => (
            <details
              key={faq.question}
              className="group border-base-300 bg-base-100 rounded-2xl border p-5 open:shadow-sm">
              <summary className="text-base-content cursor-pointer list-none text-base font-semibold marker:hidden">
                <span className="inline-flex w-full items-center justify-between gap-4">
                  {faq.question}
                  <span className="text-base-content/40 transition-transform group-open:rotate-45">
                    +
                  </span>
                </span>
              </summary>
              <p className="text-base-content/60 mt-3 text-sm leading-relaxed">
                {faq.answer}
              </p>
            </details>
          ))}
        </div>
      </div>
    </section>

    <CTA
      title="The fleet is already built. Come pick your tools."
      description="Browse the catalog and install what you need — one line at a time."
      primary={{ label: 'Browse downloads', href: '/downloads/' }}
      secondary={{ label: 'View on GitHub', href: GITHUB }}
    />
  </main>
);

export default HomePage;
