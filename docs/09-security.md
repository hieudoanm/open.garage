# 09 — Security model

- **No runtime network access** — the store is static HTML/CSS/JS; there is
  nothing to inject into and no data leaves the browser.
- **No third-party scripts** — no analytics, fonts are self-hosted via
  `next/font`.
- **Install commands are links, not execution** — the store never executes
  anything; users copy install lines deliberately, and every app links to its
  source repository so scripts can be audited before use.
- **Pinned dependencies** — exact versions, lockfile committed, husky hooks
  enforce formatting and commit conventions.
