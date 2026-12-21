# 1319 — wikipathways-odd-entries

Status: WITHDRAWN. superseded by 1285

Milestone: 10

## Outcome

`pathway genes WP5098` answers despite odd entries in the publisher's file, and the offline WikiPathways floor is built from the same export the route reads.

## Why

Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `pathway genes WP5098` fails with `bad-reply` on two odd entries in the publisher's file, as ticket 1215 noted; the offline floor is built from a different export and cannot see it.

## Proof

- Proof: Outside-in case on the recorded export: WP5098 returns its genes and names the skipped entries; the floor check reads the same export.

## Starts from

- Starts from: the WikiPathways adapter and its offline floor.

## Keeps

- Keeps: Other pathways.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/wikipathways/`, pathway cases.
