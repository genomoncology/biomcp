# 1667 — The header's star count keeps itself current

Status: OPEN.

Status: OPEN.

Kind: bug.
Milestone: 1.0.2 (the website).
Worth: B, because every page shows a star count that is wrong as soon as someone adds a star.
Reported by: Ian, December 23, 2026: biomcp.org said 701 stars while GitHub had 705.
Files: site/src/components/Repository.astro, one small site script, site/scripts/check.mjs, the release steps in sdlc/decisions/ or docs that name update-stars.mjs

## Outcome

The star count in the site's header keeps itself current, and the page never waits for it.

## Cause

The number is fixed text in `site/src/data/site.json`. It changes only when someone runs `site/scripts/update-stars.mjs`.

## Decisions

- The page shows the saved number at once, as now.
- A small script then asks the site's own server for `/stars.json`, which holds `{"stars":705}`. If the answer is a whole number of 0 or more, it replaces the saved one.
- On any failure the saved number stays, with no error shown and nothing in the console. That includes a site served without this file, such as a local build.
- **The page never asks GitHub.** The content policy (`connect-src 'self'`) stays as it is.
- The count keeps its width, so nothing in the header moves when it changes.
- Running `update-stars.mjs` becomes a step before each site release, so the saved number starts close.

## Proof

- Browser tests: a new count replaces the saved one; a 404, a slow reply and a bad value each leave the saved one; with scripts off the saved one shows.
- The only request the page adds is to its own site.
- Page weight and layout shift stay within the site's limits, on a phone and a desktop.
