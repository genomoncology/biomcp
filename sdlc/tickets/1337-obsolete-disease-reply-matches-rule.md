# 1337 — obsolete-disease-reply-matches-rule

Status: COMPLETE.
Landed: 81d1310607dff05dbdfa599ad5b053f0ef18981a

Milestone: 10

## Outcome

`get disease` for an obsolete MONDO ID, and its Monarch section, follow the same obsolete rule as the phenotype and trial routes after 1271: `partial`, a notice, and a next step to the replacement the source states; when the source states no replacement, `partial` with a notice and no step. No route answers `complete` for an obsolete record.

## Why

Found in the 1271 review (2026-11-30). 1271 gave the phenotype sections, `get phenotype` and the trial condition lookup "the disease route's obsolete rule (`partial`, a notice, a next step to the stated replacement)", citing ticket 1224. On main, `get disease` for an obsolete MONDO record is `complete` with a notice and no step, and the Monarch disease section offers no step, so the disease route now does less than the routes copied from it.

## Proof

- Proof: a case for an obsolete MONDO ID with a stated replacement shows `partial`, the notice and a step to the replacement, and fails on the old code; a case for one with no stated replacement shows `partial` and no step.

## Starts from

- Starts from: ticket 1224's disease-route change, `crates/biomcp-query/src/disease/mydisease.rs` `obsolete()` (shared with the trial route by 1271), the Monarch disease section, and 1271's phenotype and trial cases.

## Keeps

- Keeps: replacements come only from source fields (MyDisease `replaced_by`, OLS `replaced_by`, Monarch `deprecated`), never from label text.

## Defers

- Defers: nothing.

## Depends on

- Depends on: 1271.
