# 1298 — one-chromosome-parser

Status: COMPLETE.
Landed: 44cffe6a5360a5e3b60c0af6987844c6fd5d6b43

Milestone: 10

## Outcome

Chromosome names are parsed in one place, the base data layer's parser, and every route accepts the same spellings: `search variant --region chrM:1000-2000` works like `chrMT:…` and like `get variant chrM-8993-T-G`.

## Why

Findings F21 (regions) and F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `search variant --region chrM:1000-2000` is refused and `chrMT:…` accepted, while `get variant chrM-8993-T-G` resolves. Chromosome naming is written by hand in 14 places, though the base data layer exports a parser nothing calls.

## Proof

- Proof: Outside-in cases: `chrM`, `chrMT`, `MT` and `M` give the same region search and get; a unit test of the one parser over every accepted spelling; the 14 hand-written copies are gone.

## Starts from

- Starts from: the base data layer's chromosome parser and the 14 call sites (find with grep).

## Keeps

- Keeps: Accepted spellings today.

## Defers

- Defers: nothing.

## Changes

- Changes: chromosome parsing call sites, variant cases.
