# 1384 — handoff-check-runs-workspace-lint

Status: COMPLETE.
Landed: 21f156f531a7b4ffc0c243cac32c5534a23274b2

Milestone: 10

## Outcome

`make handoff-check` runs the same workspace lint step the landing gate runs, so code that passes a handoff check can't fail the gate on a lint the handoff skipped. The step reuses the gate's own definition rather than a copy.

## Why

Batch gate j53280 (1382, 1383 and 1381) failed on two indexing lines in `crates/biomcp/src/grammar/batch_ids.rs` that the workspace lint forbids; every handoff check on those branches had passed because `handoff-check` doesn't run that lint. The [analysis of failures missed before landing](../records/2026-12-02-rca-focused-checks-miss-gate.md) made handoff-check the developer's last check; this closes the gap it left. Each failed gate costs about 15 to 30 minutes on the M5.

## Proof

- Proof: on main before the change, a branch with one direct index in library code passes `make handoff-check` and fails the gate's lint step; after it, `make handoff-check` fails on the same line.
- Proof: `make handoff-check` through `pm job` on the handed-off revision, with its added time noted.

## Starts from

- Starts from: `Makefile` (`handoff-check`, `landing-gate`), `scripts/landing_gate.py`.

## Changes

- Changes: the handoff-check target and its gate-stage tests.
