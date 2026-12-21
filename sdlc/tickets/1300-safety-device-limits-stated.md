# 1300 — safety-device-limits-stated

Status: WITHDRAWN. superseded by 1299

Milestone: 10

## Outcome

Adverse-event and device replies state their fixed choices: MAUDE matches the generic device name only (a notice when a brand name may undercount), FAERS and recall sort order, a superseded GTR test version warns, FDA withdrawn accelerated approvals states its limits.

## Why

Finding F22 and the step 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- MAUDE matches the generic device name only; a brand name undercounts with no notice.
- FAERS and recall sort order are unstated.
- `get diagnostic GTR000500162.6 --source gtr` is a superseded version with no warning.
- `search drug melflufen --source fda-withdrawn-approvals` states no limits.
- FDA data only through BioMCP; never fetch FDA sites.

## Proof

- Proof: Outside-in cases on recorded replies for each item.

## Starts from

- Starts from: the adverse-event and diagnostic routes and their adapters.

## Keeps

- Keeps: Counts and rows themselves.

## Defers

- Defers: nothing.

## Changes

- Changes: adverse-event and diagnostic adapters, matching cases.
