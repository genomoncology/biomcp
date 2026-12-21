# 1330 — schema-only-test-helper-gated

Status: COMPLETE.
Landed: 0436c096e075535471c6101ccf1e5a58977773f8

Milestone: 10

## Outcome

`cargo clippy -p biomcp-types --all-targets -- -D warnings` passes on its own: the test helper `pma_header()` in `crates/biomcp-types/tests/diagnostic_contracts.rs` carries the same `schema` feature gate as the only tests that call it.

## Why

The 1299 review (2026-11-30) hit a dead-code error from that helper when linting biomcp-types alone. The landing gate lints the whole workspace, where another crate enables `schema`, so main passes; a per-crate focused check, which reviewers now run instead of a full gate, fails on code it did not change. Introduced by d90236bf7 (2026-10-25).

## Proof

- Proof: the per-crate clippy command above passes with and without `--features schema`, and the workspace lint still passes.

## Starts from

- Starts from: `crates/biomcp-types/tests/diagnostic_contracts.rs` lines 160, 417, 441 and 487.

## Keeps

- Keeps: every test and lint setting; no `allow` attribute.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-types/tests/diagnostic_contracts.rs`.
