# 1529 — Fix mutation inventory JSON parsing and cfg-duplicate handling

Status: COMPLETE.
Landed: 9cce9c444c9b5c7ed47d229117cc0a46802eb0c3

## Outcome

`release/mutations.py` parses `cargo-mutants --list --json` cleanly without stderr tracing warnings corrupting JSON output, and handles exact-duplicate mutant entries emitted when `cargo-mutants` walks a Rust source file declared under mutually exclusive `#[cfg]` `#[path]` modules, so `plan`, `shard`, and `collect` succeed on the current codebase without weakening duplicate-name or exact-selection checks.

## Why

During 1.0 qualification on `aa3b57a7`, `make release-mutations` failed on two tooling bugs in `release/mutations.py`:
1. `execute()` merges `stderr=subprocess.STDOUT` into `inventory.json` and `selection.json`, and `cargo-mutants 27.1.0` emits `WARN referent of mod not found` tracing lines on `crates/biomcp-adapters/src/*/conversions.rs`, corrupting JSON parsing (`json.loads` fails at line 1 column 2).
2. Even with `CARGO_MUTANTS_TRACE_LEVEL=error`, `cargo-mutants` walks `#[path]` attributes without evaluating `#[cfg]`, emitting 36 exact-duplicate mutant rows across three files mounted under mutually exclusive `#[cfg(feature = "fetch")]` / `#[cfg(not(feature = "fetch"))]` declarations (`crates/biomcp-adapters/src/fda_withdrawals_table.rs`, `crates/biomcp-adapters/src/monarch/phenotype/matches_raw.rs`, `crates/biomcp-adapters/src/monarch/phenotype/ranking.rs`), which triggers `Native mutation inventory has duplicate names` in `plan()` and would also mismatch `len(rows) == len(expected)` in `shard()`.

## Decisions

- PM decision (2026-12-14): Keep this strictly a tooling-only fix in `release/mutations.py` and `release/test_mutations.py` (no product Rust changes, so qualified product artifacts on `aa3b57a7` stay valid per `release/qualification.md`).
- PM decision (2026-12-14): Separate stderr from stdout on `--list --json` invocations (write stderr to a sibling `*.stderr.log` file, or pass `--level error` in addition to separating stderr) so tracing output never enters `inventory.json` or `selection.json`.
- PM decision (2026-12-14): Add a shared helper in `release/mutations.py` used by both `plan()` and `shard()` that deduplicates rows ONLY when the entire mutant record is identical (same `file`, `span`, `function`, `replacement`, `genre`, `name`, etc. — exact row equality) and STILL raises `ValueError('Native mutation inventory has duplicate names')` if two rows share a `name` with any differing field. Check `collect()` as well so if `cargo-mutants` records duplicate identical outcomes for a `#[cfg]` double-mounted mutant, `collect()` handles them cleanly without silently hiding any survivor, timeout, or unrun mutant.

## Starts from

- `release/mutations.py` (`execute`, `native_args`, `plan`, `shard`, `collect`)
- `release/test_mutations.py`

## Keeps

All product crates, schemas, release metadata, and strict mutation failure semantics (any survivor, timeout, unrun selected mutant, or genuine name collision between distinct mutants still fails).

## Proof

1. Unit tests in `release/test_mutations.py` fail before the fix and pass after, covering:
   - `cargo-mutants --list --json` emitting `WARN ...` lines on stderr alongside valid JSON on stdout;
   - exact-duplicate mutant rows across `plan()` and `shard()` deduplicating cleanly;
   - two distinct mutants sharing a `name` (differing span or replacement) STILL raising `ValueError`;
   - `collect()` behavior on deduplicated/double-mounted mutants without masking survivors/timeouts/unrun entries.
2. `python3 -m unittest release/test_mutations.py` passes locally, `scripts/check_docs.py` (`internal_names`) passes, and `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

Running the actual `make release-mutations` calibration, plan, shard, and collection against `aa3b57a7` runs immediately after this tooling ticket lands.
