# 1317 — alphagenome-bad-reply

Status: WITHDRAWN. superseded by 1283

Milestone: 10

## Outcome

AlphaGenome answers SNVs it should score, or names the real cause when it cannot, instead of `bad-reply`.

## Why

Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- AlphaGenome returned `bad-reply` for 3 of 5 SNVs tried with a key; cause not diagnosed. The key is in the job environment as `ALPHAGENOME_API_KEY`; never print it.

## Proof

- Proof: The cause named with its request and reply (key redacted); an outside-in case on a recorded reply that fails on main.

## Starts from

- Starts from: the AlphaGenome adapter.

## Keeps

- Keeps: Working SNV replies.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/alphagenome/`, variant cases.
