# 1305 — shared-word-and-drug-name-rules

Status: WITHDRAWN. superseded by 1304

Milestone: 10

Depends on: 1267

## Outcome

Word splitting and the "same drug name" rule are each defined once and used everywhere.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Four word-splitters and three rules for "same drug name" exist.
- No text heuristics may be added (decision 2026-10-24); unify, don't extend.

## Proof

- Proof: Unit tests of the shared functions; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep.

## Keeps

- Keeps: Current matches.

## Defers

- Defers: nothing.

## Changes

- Changes: the call sites.
