# 01 — Requirements

## Functional

1. Render a catalog of all fleet projects: name, tagline, description,
   category, branding, repository link, landing link, install command.
2. Group apps by category (CLI, desktop, browser extension, web app, library).
3. Per-app detail sections with screenshots where available.
4. Copy-to-clipboard install commands.
5. Catalog data generated from source repositories — never hand-edited.
6. Static export deployable to GitHub Pages under `/open.garage`.

## Non-functional

1. Fully static — no server, no runtime network calls, no analytics.
2. Coverage ≥ 80% on statements/branches/functions/lines in the landing
   package.
3. First contentful paint under 1.5s on a mid-tier mobile connection.
4. Accessible: WCAG 2.2 AA contrast, keyboard navigable, semantic landmarks.
5. Dark and light themes following the system preference.
