# 1312 — gate-runs-stress-and-script-tests

Status: COMPLETE.
Landed: 34229060bf5b24f76183c051099d94597dce21cd

Milestone: 10

## Outcome

`make stress` runs the query-crate tests that flaked (1250, 1257) and every timing case, and the scripts' own tests run in the routine landing gate, so a change to census or gate scripts cannot land without them.

## Why

Finding F19 (gate coverage) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `make stress` omits the query-crate tests that flaked (1250, 1257) and 34 of 62 timing cases. The scripts' own tests run only in the full suite (`scripts/landing_gate.py`); ticket 1255's landing needed a separate docs-check job for that reason.

## Proof

- Proof: `make stress` lists the added tests; the routine gate runs the script tests; a deliberately broken script test fails the routine gate in one throwaway job.

## Starts from

- Starts from: `Makefile`, `scripts/landing_gate.py`.

## Keeps

- Keeps: Gate time stays in proportion (`skills/build-efficiency.md`).

## Defers

- Defers: nothing.

## Changes

- Changes: `Makefile`, `scripts/landing_gate.py`.
