# 1321 — next-values-short-selectors

Status: WITHDRAWN. superseded by 1316

Milestone: 10

## Outcome

`next_values.rs` accepts a one- or two-digit record selector only when that exact value is the selector's own value in the reply, not whenever any number in the reply equals it.

## Why

Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `next_values.rs` accepts a one- or two-digit record selector whenever any number in the reply equals it (ticket 1255's check).

## Proof

- Proof: The check fails on a planted step whose short selector matches only an unrelated number; passes on all recorded cases.

## Starts from

- Starts from: `crates/biomcp/tests/runner/next_values.rs`.

## Keeps

- Keeps: Valid steps pass.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp/tests/runner/next_values.rs`.
