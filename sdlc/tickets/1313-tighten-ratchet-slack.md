# 1313 — tighten-ratchet-slack

Status: WITHDRAWN. superseded by 1311

Milestone: 10

## Outcome

Ratchet allowances equal measured values and a stale entry fails the ratchet.

## Why

Finding F19 (ratchet slack) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- The adapter audit allows `registry.rs` 454 lines where it has 107 and names one file that no longer exists; stale entries never fail. The missing-docs ceiling is 410 against 346 measured. Lower allowances to measured; never raise one.

## Proof

- Proof: The ratchet test fails on a stale entry and on slack above measured; it passes at the tightened values.

## Starts from

- Starts from: the adapter audit config and the ratchet tests (`cargo test -p biomcp --test ratchets`).

## Keeps

- Keeps: No allowance raised.

## Defers

- Defers: nothing.

## Changes

- Changes: ratchet configs and tests.
