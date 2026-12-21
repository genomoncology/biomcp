# 1320 — batch-get-absent-input-status

Status: COMPLETE.
Landed: e4d553ae9a6d3f29d2e52c8e143d1cae0cf90243

Milestone: 10

Depends on: 1273

## Outcome

A batch `get` whose inputs include one that is absent reports a top-level status that reflects it (`partial` with the absent input named), not `complete`.

## Why

Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- A batch `get` with one absent input is `complete` at the top level.

## Proof

- Proof: Outside-in case on recorded replies: a two-input batch get with one absent input reads `partial` naming it.

## Starts from

- Starts from: the batch get status roll-up in `crates/biomcp-query/src/status.rs` and `run.rs`.

## Keeps

- Keeps: All-present batches.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/status.rs`, cases.
