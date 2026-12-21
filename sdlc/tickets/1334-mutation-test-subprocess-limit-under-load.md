# 1334 — mutation-test-subprocess-limit-under-load

Status: WITHDRAWN. superseded by 1335

Milestone: 10

## Outcome

`release/test_mutations.py` passes or fails only on the behavior it tests when the docs check runs on a loaded build machine; its cause is named first, and a product fault is fixed in the product.

## Why

The 1282 review (2026-11-30) saw `make docs-check` fail in `test_candidate_scope_reserves_setup_and_baseline_cost` on a loaded landing machine (pm job j51150): the test helper `call` (`release/test_mutations.py:159-161`) gives each subprocess a fixed 15-second limit, and it ran out. 1282 does not touch `release/`. Every batch gate runs the docs check, so this can fail a batch for a reason no ticket in it caused. Under the F20 ruling (coordinator, 2026-11-30): name the cause first; scale a test's own allowance only if it was measuring machine load; if the code under test is slow for a reason of its own, fix that.

## Proof

- Proof: the named cause, with the log line that shows it; the test passes repeated runs under load from a parallel build; if the limit stays, it is a named, configurable default as in 0669.

## Starts from

- Starts from: the j51150 log, `release/test_mutations.py` (the `call` helper and line 216's `communicate(timeout=15)`), and ticket 0669's rule that short test deadlines start after setup.

## Keeps

- Keeps: every assertion of the test; never loosen a check to pass.

## Defers

- Defers: nothing.

## Changes

- Changes: the test harness or the mutation runner, depending on the cause.
