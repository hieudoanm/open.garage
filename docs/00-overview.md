# 00 — Overview

**open.garage** is the app store for hieudoanm's projects — a single static
storefront where every `open.*` tool, `companion.*` browser extension and
`opm.*` package is browsable, explained and installable.

## Problem

The fleet has dozens of independently-versioned projects, each with its own
landing page, install script and release artifacts. Discovering what exists —
and how to install it — requires hunting across repositories.

## Solution

One catalog, generated from the source repositories themselves:

- **Browse** every app with its real description, branding and screenshots
- **Install** with a copy-paste command (`curl | bash` per project) or direct
  download links to release artifacts
- **Trust** that the metadata is fresh, because `scripts/sync-catalog.mjs`
  regenerates it from the repos rather than hand-maintained copy

## Non-goals

- Not a package manager — installation is delegated to each project's own
  install script or release artifacts
- Not a commercial store — no accounts, payments, ratings or reviews
- Not a runtime — the storefront is a fully static site with no server

## Users

- Anyone discovering the fleet for the first time
- Returning users grabbing an install command for a new machine
- The maintainer, as a fleet-wide inventory and freshness check
