# 1649 — The label history case passes on a busy machine

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: our own test, failed once; back if it fails again.

Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0 (seen once during release checks, on a busy machine).
Files: tests/cases/drug/label-currency-history.yaml, crates/biomcp-adapters/src/pdf/child.rs, crates/biomcp-query/src/drug/drugsfda/history.rs

## Outcome

The `drug/label-currency-history` case passes on a busy machine, and a person on a busy computer isn't told a label can't be read when it only needed longer.

## Evidence

The case failed once under load before the 1.0 release.

## Expected

A replayed case gives the same answer however busy the machine is.

## Likely cause, to confirm

The PDF read's time limit runs on the real clock while the replay's other waits don't, so a slow machine uses it up. Reproduce it first by running the case while other work fills the processor.

## Keeps

The time and memory limits that stop a hostile PDF. Don't raise a limit only to make the case pass.

## Proof

- The case fails under a stated load today, and passes 50 times in a row under the same load after the fix.
- A PDF that really runs too long is still refused.
