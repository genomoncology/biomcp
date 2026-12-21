# 1268 — ddinter-unresolved-partner-partial

Status: COMPLETE.
Landed: c1100ea006625112cb1b39084b423c1ab6d69362

Milestone: 10

## Outcome

`get drug X interactions --source ddinter --partner Y` returns `partial` with an `incomplete` entry naming the unresolved partner when DDInter cannot resolve Y, never `complete` with zero pairs; help states which side the salt-word rule describes.

## Why

Finding F5 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): an interaction lookup reads clean when the question was never put.

## Evidence

- After `biomcp sync ddinter`: `get drug osimertinib interactions --source ddinter --partner Coumadin` is `complete`, total 0, with a notice "Could not resolve" and a hint that the reply "cannot say whether they list the pair"; `--partner warfarin` returns the Moderate pair (j50379, j50396).
- `tests/cases/drug/ddinter-pair.yaml` expects `complete` for an unknown partner; correct it.
- Cause: `crates/biomcp-query/src/drug/ddinter.rs` sets status from the anchor drug only.
- Weigher: the salt-name half (`get drug "warfarin sodium" interactions` is `absent`) is designed behaviour (ticket 1210); reword the help line "Generic names accept one trailing salt or ester term" to say it describes the match against a source name, with no code change.

## Proof

- Proof: Outside-in case on the recorded DDInter store: an unresolved partner gives `partial` with an `incomplete` entry naming it; a resolved partner with no pair stays `complete`, 0.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/ddinter.rs`, `tests/cases/drug/ddinter-pair.yaml`, the DDInter help text.

## Keeps

- Keeps: Resolved-partner replies; salt-word matching (ticket 1210).

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/drug/ddinter.rs`, drug cases, help text.
