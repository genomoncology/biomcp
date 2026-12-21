# 1338 — sweep-unread-reply-recordings

Status: COMPLETE.
Landed: 1b0406408cf4c83851ad00eeaa58b182f8343c34

Milestone: 10

## Outcome

Every recording folder under `tests/replies` is read by a case, a proof or code; folders nothing reads are deleted, so no recording in the repo stands for behaviour that nothing checks.

## Why

Found in the 1326 review (2026-11-30). 1326 deleted the unread `tests/native/case-inputs/` cases and, with them, 9 recording folders only those cases named. A rough scan then found 75 of 683 recording folders under `tests/replies` with no literal reference, such as the `gene/constraint/synthetic-*` and `disease/seer-synthetic/*` sets. Many are probably named by code at runtime, so each needs its readers found before anything is deleted.

## Proof

- Proof: a list (in the review) of each unreferenced folder with the reader found or "none"; only "none" folders are deleted; all cases and proofs pass; a cheap check in `make ratchets` fails on a planted recording folder that nothing reads, if one can be written without heuristics on folder names.

## Starts from

- Starts from: the 1326 review's search method (runners find recordings only by the path a case names; code may build paths at runtime), `tests/replies/*/README.md`.

## Keeps

- Keeps: the four `tests/native/orcid/*.yaml` files and the `tests/native/author*` live checks named by the 0973 ruling; every case and assertion.

## Defers

- Defers: the three `tests/native/author*` files with no `live_check` line.
