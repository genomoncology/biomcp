# 1530 — Work around cargo-mutants StructField filter bypass in release/mutations.py

Status: COMPLETE.
Landed: 0a532709985ba5f093c86337b4d3a7bf39c7b5b8

## Outcome

`release/mutations.py` works around the upstream `cargo-mutants 27.1.0` bug where `genre == "StructField"` mutants bypass `--re` and `--exclude-re`, so `shard()` and `collect()` succeed cleanly when selected files contain struct-update (`..base`) expressions without weakening exact selection or planned-mutant enforcement.

## Why

During 1.0 mutation calibration, `cargo-mutants 27.1.0` returned 10 extra unselected `StructField` mutants (`delete field ... from struct ... expression`) in selected files (`crates/biomcp-adapters/src/alphagenome/score_envelope.rs` and `crates/biomcp-adapters/src/article_rights/policy.rs`) even when `--re` excluded them (and even under `--re '^NEVER_MATCH$' --exclude-re 'delete field'`). Because `shard()` requires `observed == expected` and `collect()` rejects any mutant outside `plan['selected']`, calibration and planned runs both abort on this upstream tool bug.

## Decisions

- PM decision (2026-12-14): Keep this strictly a tooling-only fix in `release/mutations.py` and `release/test_mutations.py` (zero product crate changes, so qualified product runs stay valid) and note the `cargo-mutants 27.1.0` `StructField` filter-bypass bug in `release/mutations.py`.
- PM decision (2026-12-14): In `shard()`:
  - Require every planned mutant in `expected` to appear in `observed` with identical definition (`all(observed.get(name) == row for name, row in expected.items())`).
  - Allow extra rows in `observed` beyond `expected` ONLY when every extra row has `row.get('genre') == 'StructField'` and `row.get('file') in files`; any missing/altered expected mutant or any non-`StructField` / out-of-scope extra STILL fails with `ValueError('Native shard selection differs from the exact plan')`.
  - Record `extra_struct_field` (sorted list of extra `StructField` mutant names) in `selection-check.json`.
- PM decision (2026-12-14): In `collect()` / `add_outcomes()`:
  - Load `extra_struct_field` from each shard's `selection-check.json` (defaulting to empty when absent in existing unit fixtures).
  - If an outcome's mutant is not in `plan['selected']`, accept it ONLY when `mutant.get('genre') == 'StructField'` and its name is in that shard's `extra_struct_field`, recording it separately in `report['extra_unfilterable']` (name + summary) without counting it in `caught`, `survivors`, `unviable`, `timeouts`, `completed`, `phases`, or `seen`. Any other unexpected mutant STILL raises `ValueError('Unexpected or repeated native mutant: ' + name)`.
  - Selected `StructField` mutants (those actually in `plan['selected']`) remain strictly checked like any other selected mutant.

## Starts from

- `release/mutations.py` (`shard`, `collect`, `add_outcomes`)
- `release/test_mutations.py`

## Keeps

All product crates, schemas, release metadata, and strict mutation enforcement (any missing planned mutant, any non-`StructField` extra mutant, any unexpected outcome, or any survivor/timeout/unrun selected mutant still fails).

## Proof

1. Unit tests in `release/test_mutations.py` fail before the fix and pass after, covering:
   - `shard()` succeeding and recording `extra_struct_field` when `cargo-mutants` leaks unselected `StructField` mutants in a selected file;
   - `shard()` STILL failing when a leaked extra mutant has a different genre (e.g. `FnValue`) or out-of-scope file, or when any planned mutant is missing;
   - `collect()` accepting recorded `extra_struct_field` outcomes into `report['extra_unfilterable']` without distorting `completed`/`calibration_complete`/`caught`/`survivors`, while STILL failing on unexpected non-`StructField` outcomes or unrecorded `StructField` outcomes, and STILL failing if a *selected* `StructField` mutant survives.
2. `python3 -m unittest release/test_mutations.py`, `scripts/check_docs.py` (`internal_names`), and `relay ticket check` (`make handoff-check`) pass on the pushed branch.

## Defers

Running the 1.0 mutation calibration (`--measure`) and planned run (`plan`/`shard`/`collect`) runs immediately after this tooling ticket lands.
