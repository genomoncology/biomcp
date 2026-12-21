# 1322 — synonymous-search-returns-stop-gain

Status: COMPLETE.
Landed: 56fbfde61cba4ebb2d4856e724def3524728b1ac

Milestone: 10

## Outcome

`search variant --gene G --protein 'X123='` (a synonymous change) returns only synonymous records at that position, never a different change at the same codon.

## Why

Found by the review of ticket 1265 (2026-11-30): a synonymous search returns the stop-gain record, a wrong answer on a taught search. Ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `biomcp search variant --gene FANCM --protein 'Q1701='` returns ClinVar 412519, which is the stop-gain record (p.Gln1701*), seen by the 1265 reviewer in job j50765 at 53cbd5c5c.
- Synonymous inputs go to ClinVar and do not use the SnpEff spellings; reproduce on current main first and find how ClinVar's query or BioMCP's row matching admits the stop-gain.

## Proof

- Proof: an outside-in case on recorded replies: the FANCM `Q1701=` search returns no stop-gain row; a synonymous record at a position that has one is returned.

## Starts from

- Starts from: `crates/biomcp-types/src/query/protein_change.rs`, `crates/biomcp-types/src/query/variant_search.rs` and the ClinVar search adapter.

## Keeps

- Keeps: stop-gain and missense searches (ticket 1265).

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-types/src/query/`, `crates/biomcp-adapters/src/clinvar/`, variant cases.
