.PHONY: all check landing-check assets catalog install clean \
	landing-format landing-lint landing-typecheck landing-test landing-build

LANDING_DIR := packages/landing

all: check

landing-format:
	cd $(LANDING_DIR) && pnpm format:check

landing-lint:
	cd $(LANDING_DIR) && pnpm lint

landing-typecheck:
	cd $(LANDING_DIR) && pnpm typecheck

landing-test:
	cd $(LANDING_DIR) && pnpm test:coverage

landing-build:
	cd $(LANDING_DIR) && pnpm build

landing-check: landing-format landing-lint landing-typecheck landing-test landing-build

check: landing-check

assets:
	cd assets && ./sync-assets.sh

catalog:
	node scripts/sync-catalog.mjs

clean:
	rm -rf node_modules packages/*/node_modules packages/landing/.next packages/landing/out
