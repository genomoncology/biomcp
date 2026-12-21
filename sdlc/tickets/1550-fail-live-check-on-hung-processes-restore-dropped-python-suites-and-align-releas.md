# 1550 — Fail live check on hung processes, restore dropped Python suites, and align 1.0.0 release date

Status: COMPLETE.
Landed: 7a782d8534487558762913bd9bbdf5aaa7ce62d8

## Outcome

1. `scripts/nightly_live_check.py` fails closed on hung commands / no reply (`TimeoutExpired` / empty output) instead of classifying up to three hung processes as `upstream-outage (unsettled)`.
2. `Makefile` `script-tests` restores `scripts/test_linux_fixture_cache.py` and `scripts/test_installed_smoke_section.py` (with matching `scripts/check-paths.json` coverage).
3. `CHANGELOG.md` and `CITATION.cff` carry the `2026-12-16` release date before freezing the final 1.0.0 candidate commit.

## Why

Independent pre-release review on `b1f474581` flagged two gate regressions and the release-date prerequisite:

1. `scripts/nightly_live_check.py:254-256,360-368` classified `subprocess.TimeoutExpired` (no reply from a hung process) as `upstream-outage (unsettled)`, allowing up to three repeatedly hung processes to pass (`scripts/test_nightly_live_check.py:269-275`).
2. `scripts/test_linux_fixture_cache.py` and `scripts/test_installed_smoke_section.py` (covering SQLite evidence retention, fixture integrity, observer failure, and cleanup) fell out of `Makefile:246-263` when `PYTHON_SCRIPTS` were removed from `make stress`.
3. `CHANGELOG.md` and `CITATION.cff` must be dated to the release date (`2026-12-16`) **before** freezing and qualifying the final commit so the append-merge check is not invalidated by a later redating commit.

## Decisions

- PM decision (2026-12-16):
  - In `scripts/nightly_live_check.py`, treat hung processes (`subprocess.TimeoutExpired` / no reply) as hard failures (`FAIL`), never `upstream-outage (unsettled)` — reserve `upstream-outage (unsettled)` strictly for explicit structured upstream outage replies (`unavailable`, `rate-limited`, `http-5xx`, `deadline-exceeded` returned cleanly by BioMCP).
  - Add `scripts/test_linux_fixture_cache.py` and `scripts/test_installed_smoke_section.py` to `Makefile` `script-tests` (and verify `scripts/check-paths.json` routes changes cleanly).
  - Update `CHANGELOG.md` (`## 1.0.0 (2026-12-16)`) and `CITATION.cff` (`date-released: '2026-12-16'`).

## Starts from

- `scripts/nightly_live_check.py`
- `scripts/test_nightly_live_check.py`
- `Makefile`
- `CHANGELOG.md`
- `CITATION.cff`

## Keeps

All other `nightly_live_check.py` outage separation and fail-closed missing-input checks, zero-skip `docs-check`, and `make stress` concurrency checks.

## Proof

`scripts/test_nightly_live_check.py` verifies `TimeoutExpired` / no-reply fails non-zero (never `upstream-outage`); `make script-tests` runs and passes `scripts/test_linux_fixture_cache.py` and `scripts/test_installed_smoke_section.py`; `CHANGELOG.md` and `CITATION.cff` match `2026-12-16`; `handoff-check` passes.

## Defers

None — blocks 1.0 release.
