# 10 — Performance budgets

- Static HTML for every route — no client-side data fetching waterfalls.
- Images through `next/image`-compatible static optimization or pre-sized
  PNGs; screenshots lazy-loaded.
- Total first-load JS under 200 KB compressed for the catalog route.
- Lighthouse performance ≥ 95 on mobile for the home route.
- Filtering is in-memory over the embedded catalog — no layout thrash, no
  network.
