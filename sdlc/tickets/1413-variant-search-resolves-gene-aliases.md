# 1413 — variant-search-resolves-gene-aliases

Status: WITHDRAWN. superseded by 1421

Milestone: 10

## Outcome

`search variant --gene HER2` returns what `--gene ERBB2` returns, with a notice naming the gene searched. An ambiguous alias (MLL2, TAZ, p16) returns `partial` with the candidate genes, as `get gene` does. `get variant "p16 A148T"` follows the same rule. No alias returns "complete, 0" without the gene having been resolved.

## Why

Finding B3 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: ClinVar is reported to hold no HER2 variants.

## Proof

- Proof: same-question cases from saved replies: HER2/ERBB2 (ClinVar), MLL2/KMT2D, p16/CDKN2A with a protein change; failing before the change.

## Starts from

- Starts from: `crates/biomcp-query/src/variant/search.rs:30-48`, and how article, trial and pathway search resolve genes through HGNC.

## Keeps

- Keeps: searches by official symbol, by HGNC ID, and the 1405 symbol retry.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/variant/`, cases.
