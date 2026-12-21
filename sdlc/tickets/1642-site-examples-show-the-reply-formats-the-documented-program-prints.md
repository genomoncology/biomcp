# 1642 — Site examples show the reply formats the documented program prints

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Found in: the 1.0.0 documentation site. A site fix needs no BioMCP release.
Files: site/scripts/run-examples.mjs, site/scripts/check.mjs, site/scripts/check.test.mjs, site/src/lib/examples.mjs, site/examples/results-envelope/output.txt

## Outcome

No example on the site shows a reply format that the documented program doesn't print.

## Evidence

2026-12-21: the reply envelope page's example, `site/examples/results-envelope/output.txt`, shows `"schema": "biomcp.trial-page/20"`. Released 1.0.0 prints `biomcp.trial-page/21`, and the site's own schema page says 21. The stale example is also in the live `llms-full.txt`. It is still there on main bc81c1987.

It is the only one. Every other schema ID under `site/examples/` is one that released 1.0.0 lists in `biomcp schema`, and all 157 reply schema pages on the live site match the release.

## Cause

The site build runs `run-examples.mjs --check --exact-only`, so an example whose answer changes from day to day isn't compared, not even its schema ID.

## Decisions (PM, 2026-12-21)

- Record the example again.
- The site build reads every schema ID in the saved example outputs and fails, naming the example, when the program doesn't list that ID. This needs no request to a source.

## Starts from

`site/scripts/run-examples.mjs`, `site/scripts/check.mjs`, `site/src/lib/examples.mjs`, `site/examples/results-envelope/`.

## Keeps

Examples with changing answers are still not compared word for word. The upgrade page and release notes may name old formats.

## Proof

- The new check fails on today's site, names `results-envelope`, and passes after the example is recorded again.
- `make docs-check` and `make site-build` pass.
