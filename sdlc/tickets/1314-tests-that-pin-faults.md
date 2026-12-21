# 1314 — tests-that-pin-faults

Status: WITHDRAWN. superseded by 1311

Milestone: 10

Depends on: 1266
Depends on: 1268
Depends on: 1275

## Outcome

Case steps that assert a fault as correct are corrected to the right expectation, and every case step that expects `complete` with an empty result also asserts the notice, hint or reason that explains the empty.

## Why

Finding F19 (tests that pin the limit) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `protein/examples.yaml`: a synthetic reply says EGFR is in complex CPX-715; live it is not. Re-record.
- `variant/search-shorthand` steps 6 to 8 (`complete`, 0, no notice).
- `adverse-event/received-counts.yaml` step 13 (`complete`, 0 for a month the publisher has only partly released, while the aggregate is `partial`).
- Of 75 steps that expect `complete` with an empty result, 29 assert no notice, hint or reason. `drug/ddinter-pair.yaml`, `trial/wider-zero.yaml` and `pathway/wikipathways-missing.yaml` are fixed in 1268, 1266 and 1275.
- Where the correct expectation needs a product fix not yet ticketed, file it as a new ticket and report it to the PM.

## Proof

- Proof: Each corrected step fails on the old expectation; a runner check fails on a `complete`-empty step with no notice, hint or reason assertion.

## Starts from

- Starts from: the named case files and `crates/biomcp/tests/runner/`.

## Keeps

- Keeps: Correct expectations.

## Defers

- Defers: nothing.

## Changes

- Changes: the named cases, runner.
