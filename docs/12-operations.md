# 12 — Operations

## CI

One workflow (`ci-landing.yaml`): typecheck → lint → test:coverage → build →
deploy to Pages. Concurrency-canceled per branch.

## Code style

- Prettier for all JS/TS/JSON/MD/CSS/YAML — enforced by lint-staged on
  pre-commit.
- ESLint flat config in the landing package.
- Conventional Commits enforced by commitlint (`type(scope): subject`).

## Contribution flow

1. Branch from `master`, commit with conventional messages.
2. `make check` green locally.
3. PR — CI must pass; squash merge.

## Dependency management

Exact pinned versions; update deliberately, regenerate the lockfile, verify
`make check` end to end.
