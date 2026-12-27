import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import HomePage, { metadata } from '../page';

describe('HomePage', () => {
  it('renders the hero, features, install and CTA sections', () => {
    render(<HomePage />);

    expect(
      screen.getByRole('heading', {
        level: 1,
        name: /every app in the fleet\. one garage/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /a store in shape, not in commerce/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /one line per app\. that is the whole install/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /answers in plain language/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /the fleet is already built\. come pick your tools/i,
      })
    ).toBeInTheDocument();
  });

  it('shows real install one-liners in the terminal', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain(
      'curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.voice/master/scripts/install.sh | bash'
    );
    expect(container.textContent).toContain('open.vectors');
    expect(container.textContent).toContain('open.csv');
  });

  it('links to GitHub and the downloads page', () => {
    render(<HomePage />);
    expect(
      screen.getAllByRole('link', { name: /browse downloads/i })[0]
    ).toHaveAttribute('href', '/downloads');
    expect(
      screen.getAllByRole('link', { name: /view on github/i })[0]
    ).toHaveAttribute('href', 'https://github.com/hieudoanm/open.garage');
  });

  it('renders the storefront catalog preview', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain(
      'open.garage — the fleet storefront'
    );
    expect(container.textContent).toContain('LAN file transfer');
    expect(container.textContent).toContain('Shorts blocker');
  });

  it('renders citation-friendly FAQ content and FAQ structured data', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain('What is open.garage?');
    expect(container.textContent).toContain(
      'Is open.garage a package manager?'
    );
    expect(container.textContent).toContain('Are the apps free?');

    const scripts = container.querySelectorAll(
      'script[type="application/ld+json"]'
    );
    const faqScript = Array.from(scripts).find((node) =>
      node.textContent?.includes('FAQPage')
    );
    expect(faqScript).toBeTruthy();
    const json = JSON.parse(faqScript?.textContent ?? '{}');
    expect(json['@type']).toBe('FAQPage');
    expect(json.mainEntity).toHaveLength(5);
    expect(json.mainEntity[0].name).toBe('What is open.garage?');
  });

  it('exports canonical metadata for the home page', () => {
    expect(metadata.alternates?.canonical).toBe('/');
    const types = metadata.alternates?.types as Record<
      string,
      { url: string }[]
    >;
    expect(types['text/markdown'][0].url).toBe('/index.md');
  });
});
