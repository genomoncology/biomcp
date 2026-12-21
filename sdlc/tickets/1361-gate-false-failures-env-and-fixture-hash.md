# 1361 — gate-false-failures-env-and-fixture-hash

Status: COMPLETE.
Landed: ee0a2176753c16653cc6ebf86a8c6b2845118d67

Milestone: 10

## Outcome

`test-wait-check` ignores any `.venv` directory, such as the `tests/interop/.venv` left behind in a reused job folder. The secrets rules allow the hashed file names used for recorded fixtures, without allowing real key shapes.

## Why

Two gate failures in the root cause analysis were false: j52311 scanned a leftover virtual environment, and in j52358 the secrets scanner flagged a fixture file name ([record](../records/2026-12-02-rca-focused-checks-miss-gate.md)).

## Proof

- Proof: a `.venv` holding a file the wait check would flag is ignored; the same file outside `.venv` still fails.
- Proof: the j52358 fixture name passes `make secrets`, and a planted test key still fails.

## Starts from

- Starts from: the `test-wait-check` target and the secrets rules file.

## Keeps

- Keeps: every real key pattern.

## Defers

- Defers: nothing.

## Changes

- Changes: the wait-check script and the secrets configuration.
