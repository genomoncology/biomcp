# 1541 — Streamline per-ticket handoff-check to 2-4 minutes outside-in

Status: COMPLETE.
Landed: 6caecb4268fbc5bd7cad8733c798708715987a7b

## Outcome

`relay ticket check` (`make handoff-check`) completes in **2–4 minutes** (down from 14–28 minutes) by running fast static checks, a single Clippy pass, changed-crate tests, and one narrowed `cases` invocation without copying the repo 41 times in `test_docs.py` or running unrelated `site-build` / full 1,930-case sweeps on narrow changes.

## Why

The 2026-12-15 adversarial testing audit measured `handoff-check` at 14–28 minutes per ticket (`cases` 9m, `changed-library-tests` 3m20s, `ratchets` 2m45s including 1,800 LOC of planted-counterexample self-proofs, `docs-tests` 2m24s running `check_docs.py` 41× sequentially on full repo copies, plus unconditional `site-build` and redundant `lint-tools --test cases`).

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15):
  - Rewrite `scripts/test_docs.py` to test `check_docs.py` rules in-process against minimal fixtures (<1s instead of 41 repo copies).
  - Run `cargo fmt --check`, `check_docs.py` (1×), `secrets --since origin/main`, single `cargo clippy --workspace --all-targets -- -D warnings` (removing redundant `lint-tools --test cases`), `changed-library-tests`, and ONE narrowed `cases` invocation for affected `tests/cases/<folder>/` (running the ~466 Rust protocol trials only when `mcp/`/`fetch/`/`runner/` changed).
  - Gate `site-build` on `site/**`, `script-tests` on `scripts/**`, `release-tests` on `release/**`, and ratchet self-proofs (`proof.rs`, etc.) on `ratchets/**`.
  - Delete redundant style ratchets (`module_shape.rs`, 600-line/160-col checks covered by `rustfmt`/Clippy) and `check_test_waits.py` / `test_timing_ratchet.py` / `scripts/test_wait_audit.tsv`.

## Starts from

- `Makefile` (`handoff-check`, `cases`, `lint-tools`, `docs-tests`)
- `scripts/landing_gate.py`
- `scripts/test_docs.py`
- `crates/biomcp/tests/ratchets/`

## Keeps

Full outside-in contract coverage for every touched module, secret scanning, license/rights guards, and zero loosened product assertions.

## Proof

Measured `make handoff-check` on representative single-module Rust, docs-only, and script-only ticket diffs completes in <= 4 minutes with zero duplicated stages.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
