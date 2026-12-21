# 1315 — reach-cases-for-uncovered-sources

Status: COMPLETE.
Landed: 831efbed04cadbc97dd4476718a5ace2c7e15ab0

Milestone: 10

## Outcome

Article, author, disease (Monarch, MyDisease.info, OLS), adverse-event and device sources each have a reach case sampled by class from the source's own records, and the CIViC reach floor measures observed reach instead of counting field values.

## Why

Finding F19 (fixture concentration, CIViC reach floor) and the step 7 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Of 1,037 cases: BRAF in 56, melanoma 54, EGFR 31; of 91 reach cases 44 are the Purple Book. No article source, no disease source but ClinGen, GenCC and Orphadata, no adverse-event source and no device source but FDA premarket approval has a reach case or a weekly class.
- `scripts/civic_reach.py` replays two fixtures and one profile probe, then counts every accepted item with an allele ID or a therapy as reached; a route that drops records would not move it.
- Synthetic or single-record fixtures: Cancer Hotspots, MyVariant.info (`variant/components.yaml` is BRAF V600E only), Human Protein Atlas, DDInter, WHO prequalified medicines, LitSense, iCite.
- Split this ticket by source family if it grows past one developer's batch.

## Proof

- Proof: New reach cases fail when their route drops records (shown once in a throwaway job); the CIViC reach script fails when a replayed route drops an item.

## Starts from

- Starts from: `tests/cases/reach/`, `scripts/civic_reach.py`, `scripts/weekly_reach_floors.json`.

## Keeps

- Keeps: the historical CIViC table-eligibility floors.
- PM decision (2026-12-01): measure observed reach separately from table eligibility. Use a pinned, class-stratified cohort of expected evidence IDs and count the distinct IDs actually returned by each public route. Report both denominators. A missing eligible ID must lower observed reach and fail its check.

## Defers

- Defers: nothing.

## Changes

- Changes: `tests/cases/reach/`, `scripts/civic_reach.py`.
