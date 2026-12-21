# 1326 — delete-unread-native-case-inputs

Status: COMPLETE.
Landed: eaa38d2f64bf6f900a9a752e101acc85c2e2a545

Milestone: 10

## Outcome

Test inputs that no runner, script or build reads are deleted, starting with `tests/native/case-inputs/` (18 files), so no file in the repo asserts behavior that nothing checks.

## Why

The 1308 review (2026-11-30) found `tests/native/case-inputs/disease/retired.yaml` lines 27, 28 and 44 still expecting three refusal messages 1308 deleted; nothing reads `tests/native/case-inputs` (no reference in `crates/`, `scripts/`, `Makefile` or `docs/`), so stale expectations there pass silently and mislead readers.

## Proof

- Proof: a search of the repo finds no reader of each deleted path before deletion (recorded in the commit message or ticket), and fmt, `make landing-gate` and `make docs-check` pass after it.

## Starts from

- Starts from: `tests/native/case-inputs/`, the readers of `tests/native/` (ORCID inputs are read and stay).

## Keeps

- Keeps: every input a runner reads, including the ORCID files under `tests/native/`.

## Defers

- Defers: nothing.

## Changes

- Changes: `tests/native/case-inputs/`.
