# 1659 — Clear three library alerts published on December 22

Status: COMPLETE.
Landed: 8d2b07ab8f77b584181c1785d7496fa4afc8677d
Kind: bug.
Milestone: 1.0.1.
Worth: A, because every landing check fails until they are cleared.
Reported by: the landing check of the first 1.0.1 group, December 22, 2026.
Files: site/package.json, site/package-lock.json, tests/interop/package-lock.json

## Outcome

`make audit` passes with no new exception, and the built site doesn't change.

## Cause

Three advisories were published between 18:42 and 18:49 UTC on December 22, 2026. All three libraries only build the site or run tests. None is in the BioMCP program.

| Library | Advisory | Was | Now |
| --- | --- | --- | --- |
| postcss-selector-parser, site build | GHSA-67xj-gfww-g738 | 7.1.7 | 7.2.1 |
| domutils, site build | GHSA-pvqx-4ghw-x6gp | 3.2.2 | 4.1.2 |
| hono, client tests | GHSA-fchq-xxfc-3c5m | 4.13.23 | 4.13.28 |

domutils 3 has no fix. Its only user here is css-select, which takes domutils 4 from version 7, so `site/package.json` pins css-select 7.0.0 beside the css-what pin it already had.

## Report

- `scripts/npm_audit.py` exits 0. It failed on the three before.
- The site was built with the old and the new libraries from the same source: all 1,034 files have the same SHA-256.
- Not run here: the client tests that use hono. The landing check of the group covers what it covers; the full suite before the release runs them.
