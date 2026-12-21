# 1494 — The content-type guard's pending lists are gone

Status: COMPLETE.
Landed: 032a4fd86c0ea13c9e30161eeccc00b5c47c8912

## Outcome

Plan step Z-1 (`sdlc/planning/biodata-move.md`, Closing): `crates/biomcp/tests/ratchets/content_types/pending/` does not exist, the ratchet no longer reads it, and the repo's own records say what is true. The code to delete and the records to correct are listed under Z-1 in `sdlc/records/2026-12-12-closing-classification.md`.

## Why

Closing the BioData move: zero pending entries, and no machinery left for them.

## Starts from

The record's Z-1 section; after C1 to C5 land.

## Keeps

Rules 1, 2 and 4 of the guard, and `wrappers.txt`.

## Proof

`make ratchets`, `make docs-check`, the fast check.

## Notes

- Deleted: the `pending/` folder, `PENDING`, `check_with`, `Lists::pending` and its field, the pending arms of `listing()` and `fields()`, the exception-file attribution (exceptions are now a set read from `wrappers.txt` only), the proof `pending_lists_only_shrink` with its `FAMILY` constant and registration, and the module comment about content waiting to move.
- Kept: rules 1, 2 and 4, `wrappers.txt`, and the allowed-name word list unchanged. The `seeded` refusal assertion moved from the deleted proof into `plain_content_fails`, and that proof now also shows a file left at the old pending path excuses nothing.
- `scripts/test_check_paths.py` now names `content_types/wrappers.txt` as the nested list file the ratchet rule must cover; `scripts/check-paths.json`'s reason no longer mentions content-type pending lists.
- Records: 1393, 1394 and 1396 each gained a "Completed by" line. `sdlc/planning/architecture.md` section 4 states the December 3 split and names the guard. `ROADMAP.md` gains a ticked foundations line for it. `sdlc/plan.md` "After 1.0" already qualifies the October 30 ruling as clinical records only (FHIR and OMOP), so it is unchanged. The dated planning study and audit records stay as written.
