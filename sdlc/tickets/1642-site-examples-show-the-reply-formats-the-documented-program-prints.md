# 1642 — Site examples show the reply formats the documented program prints

Status: COMPLETE.
Landed: 8837a9e8d0f5e558a3de71b4ac0904688ecae1a2
Kind: bug.
Milestone: 1.0.1.
Worth: B, because a reader of the reply page is shown a format the program no longer prints.
Reported by: The test runs Ian commissioned, sent on December 21, 2026, and checked again on the released 1.0.0.
Found in: the 1.0.0 documentation site. A site fix needs no BioMCP release.
Files: site/examples/results-envelope/output.txt

## Outcome

The reply envelope page shows the format that 1.0.0 prints.

## Evidence

2026-12-21: the reply envelope page's example, `site/examples/results-envelope/output.txt`, shows `"schema": "biomcp.trial-page/20"`. Released 1.0.0 prints `biomcp.trial-page/21`, and the site's own schema page says 21. The stale example is also in the live `llms-full.txt`. It is still there on main bc81c1987.

It is the only one. Every other schema ID under `site/examples/` is one that released 1.0.0 lists in `biomcp schema`, and all 157 reply schema pages on the live site match the release.

## Cause

The site build runs `run-examples.mjs --check --exact-only`, so an example whose answer changes from day to day isn't compared, not even its schema ID.

## Decision

Record the example again. Add no new check: this is the only stale example, and it happened once.

## Keeps

Examples with changing answers are still not compared word for word. The upgrade page and release notes may name old formats.

## Proof

- The example shows `biomcp.trial-page/21`, and so does `llms-full.txt` in a fresh site build.
- `make docs-check` and `make site-build` pass.

## Report

- Recorded `results-envelope` again with `node scripts/run-examples.mjs results-envelope`, using the released 1.0.0 (commit e543b6b7865b, Linux x86_64 archive checked against its published SHA-256). Only that example's `output.txt` and `ran` changed; no other example was touched.
- Besides the schema ID, the live values moved: the trial count, the registry date, the trial named in a notice and the next-page token.
- `/results/` is the only page that shows this example. Its text names fields, not values, and still matches, so no page changed.
- Job 4234 on 18c4b4022: `make docs-check` and `make site-build` pass. In that fresh build the example, `llms-full.txt` and the reply envelope page show `biomcp.trial-page/21`, and none shows `/20`.
- An earlier job, 4220 on 8b76a8c80, failed `make docs-check` on a line in ticket file 1655 that came from main. Main had since fixed it, so this branch merged main and ran again.
- The only commit after job 4234 adds this report. No check was added, and nothing is deferred.
