# 1293 — gene-validity-classification-words

Status: COMPLETE.
Landed: 9677f9078c7ccea6f75561a132a6b24b4777dafa

Milestone: 10

## Outcome

`--classification` accepts only words a gene-validity source uses, matching each source's own word, and refuses a word neither source uses instead of returning `complete` with zero.

## Why

Finding F21 (ClinGen and GenCC) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Whether "Refuted" and "Refuted Evidence" are one class is a clinical question left listed; this ticket does not merge them.

## Evidence

- `get disease MONDO:0016248 gene-validity --classification refuted` matches ClinGen's 3 rows and none of GenCC's; `"Refuted Evidence"` matches GenCC's 3 and none of ClinGen's. An unknown word returns `complete` with 0.
- `get disease MONDO:0044970 gene-validity --section-limit 50` shows 50 ClinGen rows and none of GenCC's 260: state the sort (F22).

## Proof

- Proof: Outside-in cases on recorded replies: an unknown classification word is a usage refusal listing each source's words; each source's word matches its rows; the sort is stated.

## Starts from

- Starts from: the gene-validity section and its filter in `crates/biomcp-query/src/`.

## Keeps

- Keeps: Matches on each source's own words.

## Defers

- Defers: nothing.

## Changes

- Changes: gene-validity code, disease and gene cases.
