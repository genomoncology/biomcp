# 1418 — small-release-fixes

Status: COMPLETE.
Landed: a402882c0dba6438a0c2e742f94e641e0e523ddb

Milestone: 10

## Outcome

(1) `.github/workflows/release.yml`: the PyPI job needs the GitHub release job. (2) A stdio MCP save into a folder cannot write a dot-file: the hidden-file check applies to the final path. (3) `search diagnostic --source fda-cdx --biomarker PDL1` or `CD274` says the filter matches FDA wording and offers `PD-L1` when it finds nothing. (4) Free-text `search trial --condition` carries a notice pointing to `--condition-id`. (5) Empty PubMed warning notices are dropped; the `get drug` help text is whole; the refusal "expected a supported command with checked arguments" names what was wrong. (6) Cleanup from the review: internal machine nicknames in two source comments and a test README, `.claude-plugin/marketplace.json` and `manifest.json`/`server.json` descriptions agree with the README, `docs/development.md` and the installer job no longer set up the old Pages site, stale `sdlc/plan.md:3` and `ROADMAP.md` pointers, the stale PDF decision note and comment, the two `#[ignore]` tests are run or removed, release date in CHANGELOG and CITATION handled by the release step, LICENSE holder agrees with the manifests.

## Why

Findings S5, S7 and Cleanup of `sdlc/records/2026-12-08-adversarial-review-1-0.md`.

## Proof

- Proof: `make landing-gate` passes; a test for the dot-file save; a case for the diagnostic notice.

## Starts from

- Starts from: the S7 and Cleanup sections with their file references.

## Keeps

- Keeps: behaviour of everything not listed.

## Defers

- Defers: internal names inside `sdlc/` history files (ticket 0294 history replacement rules decide those).

## Changes

- Changes: the files named in the findings.
