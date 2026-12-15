# 1531 — Include adapter, types, and converter test programs in release/mutations.py

Status: COMPLETE.
Landed: 5c612aaf2dab35aa1b49cfdf56fc2b53bb599a6e

## Outcome

`release/mutations.py`'s `native_args()` includes the `biomcp-adapters`, `biomcp-types`, and `biodata-convert-example` test programs alongside `biomcp`, `biomcp-fetch`, and `biomcp-query`, and `plan()` excludes `crates/biomcp-test-support/` (test helper crate) from mutated product files, so mutation testing exercises every mutated workspace crate with its own test suite and catches mutants in adapter, type, and converter modules.

## Why

During 1.0 mutation calibration, `plan()` selected changed Rust files from across all workspace crates (`crates/*/src/*.rs`), including `crates/biomcp-adapters/src/alphagenome/{convert,envelope_budget,key_check}.rs` and `crates/biodata-convert-example/src/main.rs`. However, `native_args()` only ran `--test=cases --test=fetch --test=query` (`biomcp`, `biomcp-fetch`, `biomcp-query`) and never ran `biomcp-adapters` (`adapters`, `mapped_refusals`), `biomcp-types` (`types`), or `biodata-convert-example` (`convert_example`, `variant_replies`, etc.), causing four mutants that already have dedicated tests in those crates to appear as false survivors.

## Decisions

- PM decision (2026-12-15): Keep this a tooling-only fix in `release/mutations.py` and `release/test_mutations.py` (no product Rust changes, so qualified product artifacts on `aa3b57a7` stay valid).
- PM decision (2026-12-15): In `native_args()`, add the missing workspace test packages and test targets that cover mutated source crates:
  - `biomcp-adapters`: `--test-package biomcp-adapters`, `--cargo-arg=--package=biomcp-adapters`, `--cargo-arg=--test=adapters`, `--cargo-arg=--test=mapped_refusals`
  - `biomcp-types`: `--test-package biomcp-types`, `--cargo-arg=--package=biomcp-types`, `--cargo-arg=--test=types`
  - `biodata-convert-example`: `--test-package biodata-convert-example`, `--cargo-arg=--package=biodata-convert-example`, plus its integration test targets (`convert_example`, `variant_replies`, `article_replies`, `drug_replies`, `gene_replies`, `phenotype_replies`, `safety_communication_replies`, `saved_replies`)
  - Verify `biomcp-decode` has unit tests (`--lib`) or check whether `biomcp-adapters`/`biomcp-fetch` already cover it; include `--cargo-arg=--lib` only if fast and compatible with `cargo-mutants --package=...`.
- PM decision (2026-12-15): In `plan()`, exclude `crates/biomcp-test-support/` from `product` (test infrastructure helper, not shipped product code). Keep `crates/biodata-convert-example/` either tested by its own test targets above or verify its `src/main.rs:46` mutant is caught by `convert_example` / `variant_replies`.
- PM decision (2026-12-15): Verify on a targeted remote `relay-job` that the four previously surviving mutants (`biodata-convert-example/src/main.rs:46`, `alphagenome/convert.rs:18`, `alphagenome/envelope_budget.rs:19`, `alphagenome/key_check.rs:14`) are caught by the updated `native_args()`, or report immediately if any of the four genuinely lacks a test!

## Starts from

- `release/mutations.py` (`native_args`, `plan`)
- `release/test_mutations.py`
- `crates/biomcp-adapters/Cargo.toml`, `crates/biomcp-types/Cargo.toml`, `crates/biodata-convert-example/Cargo.toml`

## Keeps

All product crates, schemas, release metadata, and strict mutation failure semantics unchanged.

## Proof

1. Unit tests in `release/test_mutations.py` verify `native_args()` includes `biomcp-adapters`, `biomcp-types`, and `biodata-convert-example` test packages/targets and `plan()` excludes `crates/biomcp-test-support/`.
2. Targeted remote `cargo mutants` check confirms the updated `native_args()` runs cleanly and reports results on the 4 previously surviving mutants (`biodata-convert-example/src/main.rs:46`, `alphagenome/convert.rs:18`, `alphagenome/envelope_budget.rs:19`, `alphagenome/key_check.rs:14`).
3. `python3 -m unittest release/test_mutations.py`, `scripts/check_docs.py` (`internal_names`), and `relay ticket check` (`make handoff-check`) pass on the pushed branch.

## Defers

Running multi-shard 1.0 mutation calibration (`--measure --shards 4`) and the planned 1.0 mutation run follows immediately after this ticket lands.
