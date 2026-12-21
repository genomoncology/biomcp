# 1288 — disease-gene-sources-nothing-and-scope

Status: COMPLETE.
Landed: 60c8ca594dda01cf1785e4ccb1a48ba4469b4ec3

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: SEER, MyDisease.info, HGNC, CPIC, FDA companion diagnostics.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

## Evidence

- SEER: `get disease 999 incidence --source seer --dataset 4 --period 5` is `failed` `bad-reply`; there is no such site code.
- MyDisease.info: `get disease ORPHA:699029 synonyms`.
- HGNC: `search gene RN7SL232P`.
- CPIC: `search pgx --gene CYP2A7P1 --source cpic` is `complete`, 0, silent about CPIC's removed pairs (F22): say so.
- FDA companion diagnostics: `search diagnostic --source fda-cdx --biomarker NTRK1`.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.

## Starts from

- Starts from: the disease, gene, pgx and diagnostic routes and their adapters.

## Keeps

- Keeps: Real outages still read `failed` with their reason.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{seer,mydisease,hgnc,cpic,fda_cdx}/`, matching cases.
