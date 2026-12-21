# 1269 — clingen-section-rolls-part-status

Status: COMPLETE.
Landed: 18b2fda9c9f26ad9601ad8bef86b62416cafa941

Milestone: 10

## Outcome

The ClinGen gene section's state, its source row and the reply's `incomplete` reflect all four parts (validity, dosage, actionability, dosage evidence): a disabled ClinGen or a failed part makes the reply `partial` with the failed part named, never `complete` with an `ok` row; the envelope counts a nested failed status row.

## Why

Finding F6 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): an empty ClinGen answer under `complete`; this completes ticket 1208's outcome.

## Evidence

- `biomcp get gene FGF23 clingen --disable-sources clingen`: `complete`; the source row is `skipped`, `disabled`, the section `data` with every part skipped. With GenCC disabled the same call is `partial` (j50371).
- Actionability host unreachable: `get gene BRAF clingen --fresh` is `complete` with source row `ok` while both actionability contexts say `failed`; seen on CLI, typed tool, stale path and Markdown; lead saw it for `get gene PTEN clingen --fresh` (j50394).
- Cause: `crates/biomcp-query/src/gene/sections/clingen.rs` always builds a data section and takes the source error from validity and dosage only; `crates/biomcp/src/incomplete.rs` does not count a nested status row that carries `use`.

## Proof

- Proof: Outside-in cases on recorded replies: ClinGen disabled, and an actionability read that fails, each give `partial`, a non-`ok` ClinGen row and an `incomplete` entry naming the part.

## Starts from

- Starts from: `crates/biomcp-query/src/gene/sections/clingen.rs`, `crates/biomcp/src/incomplete.rs`.

## Keeps

- Keeps: Replies where all four parts succeed.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/gene/sections/clingen.rs`, `crates/biomcp/src/incomplete.rs`, gene cases.
