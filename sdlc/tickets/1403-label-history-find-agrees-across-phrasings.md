# 1403 — label-history-find-agrees-across-phrasings

Status: COMPLETE. Landed in batch 8107ccc3e; gate j54868 passed (handoff, schema-release, no-default-features)

Milestone: 10

## Outcome

`get drug ... label-history --find TEXT --label-section S` gives the same first-found answer for a label whatever phrasing the text uses, when the original label contains it. A section BioMCP can't bound on an older label is reported the same way for every search, and the reply never says older labels are unchecked when the same section was bounded for another search of the same label.

## Why

Found in the final-core persona recheck (BioMCP-Eval `sdlc/records/2026-12-04-final-core-recheck.md` (final-core persona recheck, build 1.0.0-04818cdf3794)), and it misled a GLM pharmacovigilance run into a wrong date: `biomcp get drug NDA215309 label-history --find MACE --label-section boxed_warning --source drugsfda` replies `partial`, marks Opzelura's original label `section-not-bounded` and says the text appears on or before SUPPL 1 (2022-07-18) with older labels unchecked; with `--find "major adverse cardiovascular events"` it replies `complete`, first found in ORIG 1 (2021-09-21). The original label contains both texts.

## Proof

- Proof: both commands as cases (recorded replies), CLI JSON and typed MCP; both report ORIG 1, 2021-09-21, `complete`.
- Proof: `make handoff-check` through `pm job`.

## Changes

- Changes: label-history section bounding and find matching, and cases.
