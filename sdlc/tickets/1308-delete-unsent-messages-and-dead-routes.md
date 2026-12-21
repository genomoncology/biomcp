# 1308 — delete-unsent-messages-and-dead-routes

Status: COMPLETE.
Landed: e9fd0c5bff0fead3a0fb60dba18ca61b09e549bc

Milestone: 10

## Outcome

Refusal messages that are never sent and the AlphaGenome predict route with no production caller are deleted, with their tests and schema entries.

## Why

Finding F24 (dead routes) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). No backwards compatibility (decision 2026-11-01): a release-candidate schema may change.

## Evidence

- About 21 refusal messages are never sent and are kept only so a release-candidate schema stays unchanged.
- The AlphaGenome predict route has no production caller.

## Proof

- Proof: `make landing-gate` and `make docs-check` pass with the messages and route removed and schemas regenerated.

## Starts from

- Starts from: `crates/biomcp-types/src/response/error/messages.rs`, the AlphaGenome adapter.

## Keeps

- Keeps: Messages that are sent.

## Defers

- Defers: nothing.

## Changes

- Changes: error messages, schemas, AlphaGenome adapter.
