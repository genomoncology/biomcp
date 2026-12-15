# 1543 — Cache backstop.yml and move LLVM coverage out of full-suite into a standalone job

Status: COMPLETE.
Landed: 1a2002adfe9ca72b7154e7700cfd4599d718845a

## Outcome

`backstop.yml` finishes in **15–25 minutes** (down from 1h20m) using `actions/cache`, and LLVM `coverage` moves out of `make full-suite` and `backstop.yml` into its own standalone periodic/pre-release target (reporting outside-in vs internal coverage split).

## Why

The 2026-12-15 adversarial testing audit found `backstop.yml` takes 80m39s because it runs with zero `actions/cache`, compiles 4 tools from source, downloads Node twice, and builds the entire workspace twice because `coverage` (14m52s on macOS) is embedded inside `make full-suite` — violating the workspace build-efficiency rule that coverage gets its own run, never inside the routine suite.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15):
  - Remove `coverage` from `make full-suite` (`scripts/landing_gate.py`) and run plain uninstrumented `make cases` once in `full-suite`/`backstop.yml`.
  - Keep `make coverage` as a standalone periodic/pre-release target.
  - Add `actions/cache` for `target/`, Cargo registry/git, `site/node_modules`, and prebuilt tool pins in `.github/workflows/backstop.yml`.

## Starts from

- `.github/workflows/backstop.yml`
- `scripts/landing_gate.py`
- `Makefile` (`full-suite`, `coverage`)

## Keeps

Complete full-suite verification on `main` (all 1,930 cases, library tests, tool proofs, MCP interop, schema-release-check, site-build, audit, secrets) and standalone LLVM coverage reporting.

## Proof

`make full-suite` completes without compiling an instrumented coverage tree (~15–20 min locally), and `backstop.yml` finishes in <= 25 min on a warm cache.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
