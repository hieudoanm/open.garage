# 00 — Overview

**open.garage** is the app store for hieudoanm's projects — a catalog, CLI,
terminal UI, native desktop storefront and static site where every public
project is browsable, explained and installable.

## Problem

The fleet has dozens of independently-versioned projects, each with its own
landing page, install script and release artifacts. Discovering what exists —
and how to install it — requires hunting across repositories.

## Solution

One catalog, generated from the source repositories themselves:

- **Browse** every app with its real description, branding and screenshots
- **Install** compatible CLI, desktop and mobile artifacts directly with the
  `garage` clients, or download any release artifact without executing it
- **Trust** that the metadata is fresh, because `scripts/sync-catalog.mjs`
  regenerates it from the repos rather than hand-maintained copy

## Non-goals

- Not a general package manager — the installer covers this fleet's published
  artifacts, not arbitrary third-party packages or dependency resolution
- Not a commercial store — no accounts, payments, ratings or reviews
- Not a software runtime — installed applications remain ordinary local
  binaries, desktop apps and mobile packages

## Users

- Anyone discovering the fleet for the first time
- Returning users grabbing an install command for a new machine
- The maintainer, as a fleet-wide inventory and freshness check
