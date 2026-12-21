# 1306 — shared-disease-id-shape

Status: WITHDRAWN. superseded by 1304

Milestone: 10

Depends on: 1271

## Outcome

Disease ID shape checks live in one function with one case rule.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Disease ID shape checks appear five times with different case rules.

## Proof

- Proof: A unit test of the shared check; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep.

## Keeps

- Keeps: IDs accepted today.

## Defers

- Defers: nothing.

## Changes

- Changes: the call sites.
