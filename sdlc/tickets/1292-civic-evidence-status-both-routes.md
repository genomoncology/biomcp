# 1292 — civic-evidence-status-both-routes

Status: COMPLETE.
Landed: fc3e16a2460d5f194073917c438825cc9181945b

Milestone: 10

## Outcome

`--evidence-status` filters CIViC assertions the same way on the variant route as on the drug route, and the same unmapped statements give the same status on both.

## Why

Finding F21 (CIViC) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `--evidence-status accepted` filters assertions on the drug route and not on the variant route; the same unmapped statements make the drug route `partial` and the variant route `complete`.
- CIViC files are at or near their 300-line limit (`civic/variant.rs`, `civic/variant_map.rs`). Never raise a size, line or catalog limit to fit the fix; split code instead.

## Proof

- Proof: Outside-in cases on recorded replies: one profile read by both routes with `--evidence-status accepted` gives the same assertion set and status.

## Starts from

- Starts from: `crates/biomcp-adapters/src/civic/` and `crates/biomcp-query/src/variant/civic.rs`.

## Keeps

- Keeps: existing drug-route filters, source evidence and the status for fully mapped claims.
- PM decision (2026-12-01): when a retained statement cannot be mapped, keep its native claim and diagnostic and report partial on both routes. Cover the fully mapped and unmapped cases.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/civic/`, `crates/biomcp-query/src/variant/civic.rs`, CIViC cases.
