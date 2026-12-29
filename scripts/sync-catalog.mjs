#!/usr/bin/env node
/**
 * Regenerate the Open Garage catalog from curated project metadata, public
 * GitHub repository metadata and latest-release assets.
 *
 * Usage:
 *   node scripts/sync-catalog.mjs [--projects data/projects.csv] [--out file]
 *
 * Set GITHUB_TOKEN or GH_TOKEN to raise the API rate limit. When neither is
 * set, an authenticated `gh` CLI token is used if available.
 */
import { execFileSync } from 'node:child_process';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const owner = 'hieudoanm';
const args = process.argv.slice(2);

const flagValue = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
};

const projectsFile = path.resolve(
  root,
  flagValue('--projects', 'data/projects.csv')
);
const explicitOut = flagValue('--out', '');
const outFiles = explicitOut
  ? [path.resolve(root, explicitOut)]
  : [
      path.join(root, 'crates/garage-core/data/catalog.json'),
      path.join(root, 'packages/landing/src/data/catalog.json'),
    ];

const metaRepositories = new Set(['hieudoanm', 'hieudoanm.github.io']);

const ghToken = () => {
  try {
    return execFileSync('gh', ['auth', 'token'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim();
  } catch {
    return '';
  }
};

const token = flagValue(
  '--token',
  process.env.GITHUB_TOKEN || process.env.GH_TOKEN || ghToken()
);

const headers = () => ({
  Accept: 'application/vnd.github+json',
  'User-Agent': 'open-garage-catalog-sync',
  ...(token ? { Authorization: `Bearer ${token}` } : {}),
});

const api = async (endpoint, allowMissing = false) => {
  const response = await fetch(`https://api.github.com${endpoint}`, {
    headers: headers(),
  });
  if (allowMissing && response.status === 404) return null;
  if (!response.ok) {
    throw new Error(
      `GitHub API ${response.status} for ${endpoint}: ${await response.text()}`
    );
  }
  return response.json();
};

const parseCsv = (text) => {
  const rows = [];
  let row = [];
  let field = '';
  let quoted = false;
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quoted) {
      if (char === '"' && text[index + 1] === '"') {
        field += '"';
        index += 1;
      } else if (char === '"') quoted = false;
      else field += char;
    } else if (char === '"') quoted = true;
    else if (char === ',') {
      row.push(field);
      field = '';
    } else if (char === '\n') {
      row.push(field);
      rows.push(row);
      row = [];
      field = '';
    } else if (char !== '\r') field += char;
  }
  if (field || row.length > 0) {
    row.push(field);
    rows.push(row);
  }
  const [header, ...records] = rows;
  return records.map((record) =>
    Object.fromEntries(header.map((name, index) => [name, record[index] || '']))
  );
};

const fetchRepos = async () => {
  const repos = [];
  for (let page = 1; page <= 10; page += 1) {
    const batch = await api(
      `/users/${owner}/repos?per_page=100&page=${page}&sort=full_name`
    );
    if (batch.length === 0) break;
    repos.push(...batch);
    if (batch.length < 100) break;
  }
  return repos;
};

const projectRepo = (repo) =>
  !repo.fork &&
  !repo.archived &&
  !repo.private &&
  !metaRepositories.has(repo.name);

const titleCase = (slug) =>
  slug
    .split(/[.-]/)
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(' ');

const inferSection = (repo) => {
  const name = repo.name.toLowerCase();
  if (name.startsWith('companion.')) return 'Companion';
  if (name.includes('chess')) return 'Chess';
  if (name.includes('football') || name.includes('bets')) return 'Football';
  if (
    name.includes('brain') ||
    name.includes('neuro') ||
    name.includes('stroke')
  ) {
    return 'Data Science';
  }
  return 'Utilities';
};

const projectMetadata = (repo, curated) => ({
  slug: repo.name,
  title: curated?.title || titleCase(repo.name),
  description: repo.description || curated?.description || '',
  url: repo.homepage || curated?.url || repo.html_url,
  repo: repo.html_url,
  section: curated?.section || inferSection(repo),
});

const checksum = (name) =>
  /(?:\.sha256|\.sha512|\.sig|\.asc)$/i.test(name) ||
  /^sha256sums$/i.test(name);

const browserPackage = (name) =>
  name.endsWith('.crx') ||
  name.endsWith('.xpi') ||
  /(?:^|-)v[23]\.zip$/.test(name) ||
  ['safari', 'chromium', 'chrome', 'firefox', 'extension-browser'].some(
    (part) => name.includes(part)
  );

const editorPackage = (name) =>
  name.endsWith('.vsix') ||
  ['vscode', 'jetbrains', 'zed', 'cursor', 'neovim', 'emacs', 'sublime'].some(
    (part) => name.includes(part)
  );

const mobilePackage = (name) =>
  name.endsWith('.apk') ||
  name.endsWith('.aab') ||
  name.endsWith('.ipa') ||
  name.includes('android') ||
  name.includes('ios') ||
  name.includes('xcarchive');

const desktopPackage = (name) =>
  name.includes('desktop') ||
  name.endsWith('.dmg') ||
  name.endsWith('.appimage') ||
  name.endsWith('.deb') ||
  name.endsWith('.rpm') ||
  name.endsWith('.msi') ||
  name.endsWith('.exe') ||
  name.endsWith('.app.zip');

const cliPackage = (name) =>
  name.startsWith('cli-') ||
  (name.startsWith('ovm-') && !name.startsWith('ovm-desktop-')) ||
  name.startsWith('omni-');

const assetKind = (label) => {
  const name = label.toLowerCase();
  if (name.includes('-server') || name.startsWith('server-')) return 'server';
  if (mobilePackage(name)) return 'mobile';
  if (editorPackage(name)) return 'extension';
  if (browserPackage(name)) return 'browser';
  if (cliPackage(name)) return 'cli';
  if (
    desktopPackage(name) ||
    (name.startsWith('open-drop-') && !name.includes('server'))
  ) {
    return 'desktop';
  }
  if (/\.(gguf|onnx|safetensors|bin)$/.test(name) && name.includes('model'))
    return 'model';
  return 'other';
};

const assetPlatform = (label) => {
  const name = label.toLowerCase();
  if (name.includes('android')) return 'Android';
  if (name.includes('ios') || name.includes('xcarchive')) return 'iOS';
  if (
    name.includes('darwin') ||
    name.includes('macos') ||
    name.includes('apple')
  )
    return 'macOS';
  if (
    name.includes('linux') ||
    ['.appimage', '.deb', '.rpm'].some((ext) => name.endsWith(ext))
  ) {
    return 'Linux';
  }
  if (
    name.includes('windows') ||
    name.includes('msvc') ||
    name.endsWith('.exe') ||
    name.endsWith('.msi')
  ) {
    return 'Windows';
  }
  if (name.includes('jetbrains')) return 'JetBrains';
  if (name.includes('vscode') || name.endsWith('.vsix')) return 'VS Code';
  if (name.includes('zed')) return 'Zed';
  if (browserPackage(name)) return 'Browser';
  return 'Other';
};

const releaseAssets = async (repo) => {
  const release = await api(
    `/repos/${owner}/${repo.name}/releases/latest`,
    true
  );
  if (!release) return [];
  return release.assets
    .filter((asset) => !checksum(asset.name))
    .map((asset) => ({
      app: repo.name,
      platform: assetPlatform(asset.name),
      label: asset.name,
      size: asset.size,
      url: `${repo.html_url}/releases/latest/download/${encodeURIComponent(asset.name)}`,
      kind: assetKind(asset.name),
    }))
    .sort((left, right) => left.label.localeCompare(right.label));
};

const mapLimit = async (items, limit, mapper) => {
  const results = [];
  for (let index = 0; index < items.length; index += limit) {
    results.push(
      ...(await Promise.all(items.slice(index, index + limit).map(mapper)))
    );
  }
  return results;
};

const main = async () => {
  const curatedRows = parseCsv(await readFile(projectsFile, 'utf8'));
  const curated = new Map(curatedRows.map((row) => [row.slug, row]));
  const repos = (await fetchRepos()).filter(projectRepo);
  const byName = new Map(repos.map((repo) => [repo.name, repo]));
  const missing = curatedRows
    .filter((row) => !byName.has(row.slug))
    .map((row) => row.slug);
  for (const slug of missing)
    console.warn(`catalog: skipping missing repository ${slug}`);

  const orderedNames = [
    ...curatedRows.map((row) => row.slug).filter((slug) => byName.has(slug)),
    ...repos
      .map((repo) => repo.name)
      .filter((name) => !curated.has(name))
      .sort(),
  ];
  const selected = orderedNames.map((name) => byName.get(name));
  const assets = await mapLimit(selected, 8, releaseAssets);
  const projects = selected.map((repo, index) => ({
    ...projectMetadata(repo, curated.get(repo.name)),
    assets: assets[index],
  }));
  const catalog = {
    schema: 1,
    source: `https://github.com/${owner}`,
    projects,
  };
  const output = `${JSON.stringify(catalog, null, 2)}\n`;
  await Promise.all(
    outFiles.map(async (file) => {
      await mkdir(path.dirname(file), { recursive: true });
      await writeFile(file, output);
    })
  );
  const assetCount = projects.reduce(
    (count, project) => count + project.assets.length,
    0
  );
  console.log(
    `catalog: ${projects.length} projects, ${assetCount} assets -> ${outFiles
      .map((file) => path.relative(root, file))
      .join(', ')}`
  );
};

main().catch((error) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
});
