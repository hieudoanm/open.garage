import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import Downloads, { metadata } from '../page';

const html = renderToStaticMarkup(<Downloads />);

describe('downloads page', () => {
  it('exports downloads metadata', () => {
    expect(metadata.title).toBe('Downloads');
    expect(metadata.description).toBeTruthy();
  });

  it('renders the fleet tagline', () => {
    expect(html).toContain('Download the fleet');
    expect(html).toContain('current project, repository and release artifact');
  });

  it('renders real catalog sections and apps', () => {
    for (const text of [
      'Desktop',
      'Command line',
      'Mobile',
      'Browser extensions',
    ]) {
      expect(html).toContain(text);
    }
    for (const app of [
      'mars',
      'open.colors',
      'open.deck',
      'companion.youtube.com',
    ]) {
      expect(html).toContain(app);
    }
  });

  it('links to current repositories and direct release assets', () => {
    expect(html).toContain('https://github.com/hieudoanm/mars');
    expect(html).toContain('https://github.com/hieudoanm/open.colors/releases');
    expect(html).toContain(
      'releases/latest/download/cli-open-colors-aarch64-apple-darwin'
    );
  });

  it('shows garage commands for local and mobile installs', () => {
    expect(html).toContain('garage install open.colors --kind cli');
    expect(html).toContain('garage install mars --kind desktop');
    expect(html).toContain('garage install open.deck --kind mobile');
  });

  it('explains device-dependent mobile installation', () => {
    expect(html).toContain('mobile');
    expect(html).toContain('phone is connected');
  });
});
