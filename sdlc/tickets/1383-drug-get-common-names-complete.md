# 1383 — drug-get-common-names-complete

Status: COMPLETE.
Landed: 64b8449b12797957dfefac7224b34fbfc65f2ceb

Milestone: 10

## Outcome

`get drug NAME` with the default MyChem source answers `complete` for a common drug name whose winner can be proved, even when MyChem reports more than 250 matches. The rule from [identity-needs-evidence](1374-identity-needs-evidence.md) still holds: the first exact hit never wins by position alone, and a tie the reply can't break stays partial or lists the candidates.

- Discovery stops once no later hit can win or tie: MyChem returns hits in descending score, so a hit scoring below the winner ends the search.
- Hits that are the same drug as the winner (the same InChIKey, ChEMBL ID or UNII, or the same normalized name with no conflicting identifier) don't compete with it; they're one drug, not rival candidates.
- `get drug aspirin` and `get drug metformin` answer complete, with the evidence they rest on, in about as many requests as before 1374 (one or two, not five).
- When a name really is ambiguous, the reply says so and names the candidates.

## Why

Review of 1374 found that aspirin (305 MyChem matches) and metformin (259) changed from complete to partial with "Read the first 250 of N", at five requests each. These are among the most common drug lookups, so persona agents would meet a partial reply and spend calls working around it. The 1374 rule is right; the stopping rule is too strict.

## Proof

- Proof: on main after 1374 lands, `get drug aspirin` and `get drug metformin` (live and recorded) come back partial; after the fix they're complete in both CLI JSON and typed MCP.
- Proof: a recorded case where two different drugs tie on rank stays partial or lists the candidates, and the 1374 MyChem witness (the second-page brand chosen from two verified name matches) still passes.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Starts from

- Starts from: the MyChem discovery code that 1374 changed (`git show` the 1374 merge for its paths).

## Keeps

- Keeps: everything 1374 keeps and adds; the 250-row read cap.

## Changes

- Changes: MyChem discovery and its cases.
