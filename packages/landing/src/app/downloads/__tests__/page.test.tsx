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
  });

  it('renders the desktop section with fleet apps', () => {
    expect(html).toContain('Desktop</h2>');
    for (const app of [
      'open.drop',
      'open.system',
      'open.csv',
      'open.md',
      'open.colors',
      'open.pokers',
    ]) {
      expect(html).toContain(app);
    }
  });

  it('renders the command-line section with fleet tools', () => {
    expect(html).toContain('Command line</h2>');
    for (const tool of [
      'open.voice',
      'open.vectors',
      'open.cv',
      'open.api',
      'open.swiss.manager',
      'omni',
    ]) {
      expect(html).toContain(tool);
    }
  });

  it('links every app to its repository and releases', () => {
    expect(html).toContain('https://github.com/hieudoanm/open.drop/releases');
    expect(html).toContain('https://github.com/hieudoanm/open.voice/releases');
    expect(html).toContain('https://github.com/hieudoanm/omni');
  });

  it('shows install one-liners for the apps', () => {
    expect(html).toContain(
      'curl -fsSL https://github.com/hieudoanm/open.voice/raw/master/scripts/install.sh'
    );
  });

  it('explains how installing works in the panel', () => {
    expect(html).toContain('How installing works');
    expect(html).toContain('plain-bash install script');
  });
});
