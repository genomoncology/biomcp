# 1380 — licensed-fixture-predicate

Status: COMPLETE.
Landed: 2354663137b59445638d8c36267d8f212e0ebb82

Milestone: 10

## Outcome

The public fixture check covers licensed sources and fields as well as noncommercial ones. A nonempty capture from a licensed source that isn't marked synthetic fails the check, through both predicates, while existing synthetic licensed captures such as the COSMIC payloads still pass.

## Why

Finding 8 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md), medium, accepted at the next fixture-gate change and before any new licensed capture is admitted. The review stances require synthetic captures for both licensed and noncommercial sources, but the check selects only noncommercial sources and fields plus the Orphadata exception. No shipped rights violation was found.

## Proof

- Proof: regression witness on 56f25ca7e: an unmarked nonempty fixture for a licensed source passes `crates/biomcp/tests/ratchets/noncommercial_replies.rs`.
- Proof: the ratchet rejects that unmarked licensed fixture and accepts the existing synthetic licensed fixtures.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `sdlc/decisions/2026-11-06-review-stances.md:11` and `crates/biomcp/tests/ratchets/noncommercial_replies.rs:16–41`.

## Keeps

- Keeps: the Orphadata exception; existing synthetic captures.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp/tests/ratchets/noncommercial_replies.rs`.
