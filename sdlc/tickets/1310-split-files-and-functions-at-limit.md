# 1310 — split-files-and-functions-at-limit

Status: WITHDRAWN. superseded by 1309

Milestone: 10

## Outcome

The eight files at exactly 600 lines and the 25 functions at exactly the 80-line limit are split so each has room.

## Why

Finding F24 (files at their limits) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Never raise a size, line or catalog limit to fit the fix; split code instead.

## Evidence

- Eight files at exactly 600 lines; 25 functions at exactly 80 lines (list them with the repo's line checks). The typed catalog is at 187,745 of 196,608 bytes: note it in the ticket; do not raise it.
- Land late, after the blocking and source tickets, so splits don't collide.

## Proof

- Proof: Mechanical gates pass with every listed file and function below its limit; all cases pass.

## Starts from

- Starts from: the repo's file and function line checks.

## Keeps

- Keeps: Behaviour.

## Defers

- Defers: nothing.

## Changes

- Changes: the listed files.
