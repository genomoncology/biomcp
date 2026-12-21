# 1290 — combination-ingredient-label-notice

Status: COMPLETE.
Landed: 8b8b51b97589ba6adc8f55d0757f1a850984f9ac

Milestone: 10

## Outcome

When `get drug <ingredient> label` finds no label because the ingredient is sold only in a combination, the notice points to `search drug <ingredient> --source openfda-label`, which lists the combination's labels; it no longer suggests a foreign-language synonym search.

## Why

Finding F14 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md), its non-clinical part; ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Whether the ingredient should return the combination's label stays a question for a clinical reviewer (listed in the record).

## Evidence

- `get drug sacubitril label --label-section boxed_warning` is `absent`; its notice suggests "Sacubitrilo", whose search returns 983 free-text hits led by an unrelated drug. `search drug sacubitril --source openfda-label` returns the combination's labels. FDA data only through BioMCP.

## Proof

- Proof: Outside-in case on recorded replies: the notice's offered search runs and lists the combination's labels.

## Starts from

- Starts from: the label route in `crates/biomcp-query/src/drug/` and its notices.

## Keeps

- Keeps: `absent` for the ingredient (pending the clinical answer).

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/drug/`, drug cases.
