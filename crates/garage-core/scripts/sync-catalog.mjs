#!/usr/bin/env node
/**
 * Sync the app catalog from the fleet's GitHub repositories.
 *
 * Reads public repo metadata (description, topics, homepage) for every
 * hieudoanm repo matching the open.*/companion.*/opm.* namespaces and emits
 * packages/landing/src/data/catalog.json. Never edit the output by hand.
 *
 * Usage:
 *   node scripts/sync-catalog.mjs [--out <file>] [--token <github-token>]
 */
import { writeFile, mkdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import process from 'node:process';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

const args = process.argv.slice(2);
const flagValue = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
};
const outFile = path.resolve(
  root,
  flagValue('--out', 'packages/landing/src/data/catalog.json'),
);
const token = flagValue('--token', process.env.GITHUB_TOKEN || '');

const CATEGORIES = [
  [/^companion\./, 'browser-extension'],
  [/^opm\./, 'library'],
  [/^open\./, 'web-app'],
];

const categorize = (name, topics) => {
  for (const [pattern, category] of CATEGORIES) {
    if (pattern.test(name)) return category;
  }
  if (topics.includes('cli')) return 'cli';
  if (topics.includes('desktop') || topics.includes('rune') || topics.includes('tauri'))
    return 'desktop';
  return 'web-app';
};

const fetchRepos = async () => {
  const headers = {
    Accept: 'application/vnd.github+json',
    'User-Agent': 'open.garage-catalog-sync',
  };
  if (token) headers.Authorization = `Bearer ${token}`;
  const repos = [];
  for (let page = 1; page <= 10; page += 1) {
    const response = await fetch(
      `https://api.github.com/users/hieudoanm/repos?per_page=100&page=${page}&sort=full_name`,
      { headers },
    );
    if (!response.ok)
      throw new Error(`GitHub API ${response.status}: ${await response.text()}`);
    const batch = await response.json();
    if (batch.length === 0) break;
    repos.push(...batch);
    if (batch.length < 100) break;
  }
  return repos;
};

const isFleetApp = (repo) =>
  !repo.fork &&
  !repo.archived &&
  /^(open\.|companion\.|opm\.)/.test(repo.name) &&
  repo.name !== 'open.garage';

const toEntry = (repo) => {
  const topics = Array.isArray(repo.topics) ? repo.topics : [];
  return {
    slug: repo.name,
    name: repo.name,
    tagline: repo.description || '',
    description: repo.description || '',
    category: categorize(repo.name, topics),
    repository: repo.html_url,
    homepage: repo.homepage || undefined,
    installCommand: `curl -fsSL https://raw.githubusercontent.com/hieudoanm/${repo.name}/master/scripts/install.sh | bash`,
    downloads: [],
    screenshots: [],
    topics,
  };
};

const main = async () => {
  const repos = await fetchRepos();
  const apps = repos.filter(isFleetApp).map(toEntry);
  apps.sort((a, b) => a.category.localeCompare(b.category) || a.slug.localeCompare(b.slug));
  const catalog = { generatedAt: new Date().toISOString(), apps };
  await mkdir(path.dirname(outFile), { recursive: true });
  await writeFile(outFile, `${JSON.stringify(catalog, null, 2)}\n`);
  console.log(`catalog: ${apps.length} apps -> ${path.relative(root, outFile)}`);
};

main().catch((error) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
});
