# 1395 — dropped-fields-every-adapter

Status: COMPLETE.
Landed: b43cb31d6f59d1a44e7d56fd6ab9a3701d32784d

Milestone: 10

## Outcome

Every source adapter has a checked list of source fields it doesn't carry, tested against one recorded reply, so a new or renamed upstream field fails a test instead of vanishing. Start from experiment item 7 (ClinicalTrials.gov, NCI and FAERS passed there); do all ~78 adapters with one shared test helper.

## Why

Review finding 7 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`), confirmed by the weighing: a source renaming a field could show a user 'no data' when data exists. Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: adding an unknown field to any recorded reply fails that adapter's check.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
