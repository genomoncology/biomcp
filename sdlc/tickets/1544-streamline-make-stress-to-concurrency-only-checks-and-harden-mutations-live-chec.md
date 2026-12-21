# 1544 — Streamline make stress to concurrency-only checks and harden mutations, live checks, and append tests

Status: COMPLETE.
Landed: 09903e884b3af43bf0dd7b5ff8dcd282933bba1a

## Outcome

`make stress` runs only true concurrency, SQLite, timeout, and resource-limit checks in **15–20 minutes** (down from 8+ hours) while honoring `RELAY_JOB_CORES`; `release/mutations.py` fails closed on incomplete calibrations and scopes tests to changed crates; `nightly-live-check` separates upstream API outages from product failures without silent skips; and `ReviewedPublicHistory`/`ReviewedSiblingHistory` run only inside `append_check.py` (never `OK (skipped=4)` in `docs-check`).

## Why

The 2026-12-15 adversarial testing audit found four structural test/gate-trust flaws:
1. `scripts/cache_process_load.py` looped 30 deterministic Python doc/release unit-test scripts 10× each (~5.5 hours) ahead of `CASE_TRIALS`/`TOOL_TRIALS` and ignored `RELAY_JOB_CORES`.
2. `release/mutations.py` ran all 1,348 YAML cases per mutant (~9–10m/mutant) and exited 0 when calibration timed out incomplete (`calibration_complete: false`).
3. `Makefile` `nightly-live-check` coupled 25 hard-failing live commands with tolerance-aware `same-question-sweep` and silently skipped missing `BIOMCP_HOSTED_STORE` / `help.json` with exit 0.
4. `Makefile` `docs-check` ran `ReviewedPublicHistory` and `ReviewedSiblingHistory` without `BIOMCP_APPEND_HISTORY`, silently reporting `OK (skipped=4)`.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15):
  - Remove `PYTHON_MODULES` and `PYTHON_SCRIPTS` from `scripts/cache_process_load.py`; keep the ~25 true concurrency/SQLite/timeout/cancel checks (including `CASE_TRIALS` and `TOOL_TRIALS`) at `ROUNDS=5` and read `RELAY_JOB_CORES` before `PM_JOB_CORES`.
  - Make `release/mutations.py` `collect()` exit non-zero when calibration is incomplete or 0 viable mutants ran, and add a fast crate-local mode for bounded advisory runs.
  - Separate transient upstream 5xx/timeouts (`upstream-outage (unsettled)`) from product failures in `nightly-live-check` and fail closed on missing required inputs instead of silent skip.
  - Move `ReviewedPublicHistory` / `ReviewedSiblingHistory` out of `docs-check` so they execute only under `release/append_check.py` with zero skipped tests.

## Starts from

- `scripts/cache_process_load.py`
- `release/mutations.py`
- `scripts/nightly_live_check.py`
- `Makefile` (`docs-check`, `nightly-live-check`, `stress`)
- `release/test_checks.py`

## Keeps

Full concurrency/lock/timeout stress coverage, strict zero-skip append-merge enforcement in `append_check.py`, and honest live-source regression detection.

## Proof

`make stress` finishes in <= 25 minutes honoring `RELAY_JOB_CORES`; `release/test_mutations.py` proves incomplete calibration exits non-zero; `docs-check` reports 0 skipped tests; `nightly_live_check` unit tests verify outage classification and missing-input refusal.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
