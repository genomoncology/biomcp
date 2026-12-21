# 1265 — stop-gain-three-letter-star

Status: COMPLETE.
Landed: 53cbd5c5cda254d95d7b545e7497e8d9908153af

Milestone: 10

## Outcome

`search variant --gene G --protein 'X123*'` and `get variant 'G X123*'` find stop-gain variants the source spells `p.Xxx123*`, by adding the three-letter form ending in `*` to the forms searched.

## Why

Finding F2 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): a taught search returns nothing for a whole class of variants.

## Evidence

- `biomcp search variant --gene FANCM --protein 'Q1701*'`: `complete`, total 0; its `source_query` searches `"Q1701\*" OR "Gln1701Ter" OR "p.Q1701\*" OR "p.Gln1701Ter"`. `get variant 'FANCM Q1701*'` is `absent`; `get variant rs147021911` resolves the record; `--protein Q1701K` finds one row; `PALB2 Q775*` is also empty (j50375).
- MyVariant.info's SnpEff field spells it `p.Gln1701*`.
- Cause: `crates/biomcp-types/src/query/protein_change.rs`, `forms()`, pairs the one-letter form with `*` and the three-letter form with `Ter` only.

## Proof

- Proof: Outside-in case on recorded replies: FANCM Q1701* by search and by get finds the record; a missense control is unchanged.

## Starts from

- Starts from: `crates/biomcp-types/src/query/protein_change.rs` (`forms()`).

## Keeps

- Keeps: Existing forms; frameshifts stay refused by the parser.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-types/src/query/protein_change.rs`, variant cases.
