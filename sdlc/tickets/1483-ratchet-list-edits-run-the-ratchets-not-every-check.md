# 1483 — Ratchet list edits run the ratchets, not every check

Status: COMPLETE.
Landed: d9d1aeb62a658fbe4add3eb7201a6bf5f9bbb740

## Outcome

A change to a ratchet's own list files (for example `crates/biomcp/tests/ratchets/content_types/wrappers.txt` or a family's pending list) runs the ratchets and the checks of the code paths the change also touches, not every check and every case.

## Why

The first landing after 1481 (1479, gate m5:759) still selected everything (`check-paths ... checks=all cases=all`). Of its 15 paths, the only one that no rule narrows is `crates/biomcp/tests/ratchets/content_types/wrappers.txt`, which many family and adapter tickets edit by a line. That one line cost the full script tests (690 s), release tests (153 s) and all 1,793 cases (887 s).

## Starts from

`scripts/check-paths.json` and `scripts/check_paths.py` (1453, 1481). Map `crates/biomcp/tests/ratchets/**` list files to the stage that runs the ratchets. A change to the ratchet's Rust code stays as it is mapped today.

## Keeps

The ratchet still runs on every such change. An unmapped path still runs everything. The backstop is unchanged.

## Proof

A `scripts/test_check_paths.py` case: 1479's 15 paths select only the FAERS-related case folders, the ratchets, and the docs and site checks.

## Developer notes

- `scripts/check-paths.json` gains one rule: `.txt`, `.pending` and `.json` files under `crates/biomcp/tests/ratchets/` (wrappers.txt, the content-type pending lists, `required.pending`, `adapter_value_ceilings.txt`, `adapter_value_audit.json`) select the `ratchets` stage only. No other code reads these files (searched the tree); `adapter_value_ceilings.txt` is compiled into the ratchets test binary, which the ratchets stage builds. Rust files under the ratchets folder and `crates/biomcp/tests/ratchets.rs` still match no rule and run everything.
- The ratchets run as their own handoff precheck (`make ratchets`, `HANDOFF_PRECHECKS` in `scripts/landing_gate.py`). At landing, a selected `ratchets` stage runs `pre-job`, whose `check-cheap` runs the docs check, fmt, the lints and `make ratchets`. So a list-only change runs the docs check, the ratchets and secrets at handoff, and rights, audit, secrets and pre-job at landing; no cases, script tests or release tests. `check_paths.py` needed no change.
- 1479's 15 paths now select the Rust group, the site build, the docs tests and the case folders adverse-event, diagnostic, grammar, help, local, mcp, reach, same-question, saved and search, with every protocol trial, and no script or release tests: the same selection as 1475's eight paths.
- The test also walks every non-Rust file under the ratchets folder, so a new list with another extension fails the test rather than silently running everything.
