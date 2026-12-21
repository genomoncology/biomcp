# 1295 — biologics-search-and-approvals-agree

Status: COMPLETE.
Landed: ec8a1dbb685943d004bccf3f19408badc285ebef

Milestone: 10

## Outcome

`search drug <biologic> --source drugsfda` and `get drug <biologic> approvals` agree: when Drugs@FDA does not hold a biologic, both say so with the same notice and status.

## Why

Finding F21 (FDA biologics) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `get drug Kymriah approvals` is `partial` with a notice; `search drug Kymriah --source drugsfda` is `complete` with 0 and no notice. FDA data only through BioMCP.

## Proof

- Proof: Outside-in cases on recorded replies: both routes give the same status and notice for Kymriah.

## Starts from

- Starts from: the Drugs@FDA routes in `crates/biomcp-query/src/drug/`.

## Keeps

- Keeps: Small-molecule replies.

## Defers

- Defers: nothing.

## Changes

- Changes: Drugs@FDA routes, drug cases.
