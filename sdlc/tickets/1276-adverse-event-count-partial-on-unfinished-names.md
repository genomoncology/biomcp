# 1276 — adverse-event-count-partial-on-unfinished-names

Status: COMPLETE.
Landed: 8f02a7b10838ed876e237fc34e447364cf386abf

Milestone: 10

## Outcome

`search adverse-event <drug>` returns `partial` with an `incomplete` entry when a drug-name lookup did not finish, so a count that covers only the typed name never reads `complete`; failed name rows stay in `sources` when a later name source answers.

## Why

Finding F8 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md): a count a third short reads `complete`, and only a notice says why.

## Evidence

- With the two name sources unreachable, `search adverse-event imatinib --limit 1 --fresh` is `complete`, total 45,876; live it is 67,898, also searching Gleevec and Glivec. Name rows read `skipped` and a notice says "name lookup unfinished; typed only" (two sub-reviewer jobs; lead j50394).
- Side defect, fix here: when a later name source answers, the earlier failed rows vanish from `sources` (nivolumab: 99,269 against 99,323).
- PM decision (2026-11-30, owner ruling relayed by the coordinator): the count becomes `partial` when the name lookup didn't finish, per design step 3 (three outcomes) of `sdlc/planning/source-design.md`. This replaces ticket 0830's choice; update the line in `docs/cautions.md` that says the search "stays complete".

## Proof

- Proof: Outside-in cases on recorded replies: an unfinished name lookup gives `partial` with an `incomplete` entry; a finished lookup is unchanged; every failed name row is listed in `sources`.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/search_names.rs`, the adverse-event search path, `docs/cautions.md`.

## Keeps

- Keeps: Totals and rows when the name lookup finishes.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/adverse_event/`, `crates/biomcp-query/src/drug/search_names.rs`, `docs/cautions.md`, adverse-event cases.
