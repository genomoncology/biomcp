# 1316 — next-step-checks-cover-surfaces

Status: COMPLETE.
Landed: 5520cd1a1da6cbb34ee2d184d8d7563264652067

Milestone: 10

## Outcome

Next-step checks cover every surface: a check runs a sample of compact-catalog next steps, the advertised typed schemas keep `additionalProperties: false` so a wrong argument name fails, and command-line steps beyond usage corrections are run.

From 1321: `next_values.rs` accepts a one- or two-digit record selector only when that exact value is the selector's own value in the reply, not whenever any number in the reply equals it.

## Why

Section "Next steps on every surface" of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1321: Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `typed_followups.rs` and `typed_replay.rs` check that a typed step names an advertised tool and fits its schema, but the advertised schemas drop `additionalProperties`, so a wrong argument name passes. No check runs a next step on the compact catalog or a command-line step other than a usage correction.
- Keep the catalog under its byte limit; Never raise a size, line or catalog limit to fit the fix; split code instead.
- (1321) `next_values.rs` accepts a one- or two-digit record selector whenever any number in the reply equals it (ticket 1255's check).
- Merged from 1321 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: Each new check fails on a planted wrong step in a throwaway job, and passes on main's recorded cases.
- Proof: (1321) The check fails on a planted step whose short selector matches only an unrelated number; passes on all recorded cases.

## Starts from

- Starts from: `crates/biomcp/tests/runner/typed_followups.rs`, `typed_replay.rs`, `word_next.rs`.; (1321) `crates/biomcp/tests/runner/next_values.rs`.

## Keeps

- Keeps: Catalog size limit.; (1321) Valid steps pass.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp/tests/runner/`, typed schemas.; (1321) `crates/biomcp/tests/runner/next_values.rs`.
