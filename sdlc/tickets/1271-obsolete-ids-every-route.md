# 1271 — obsolete-ids-every-route

Status: COMPLETE.
Landed: 5e75fd042285c084fbb106652ab3a97bd2ebe8b6

Milestone: 10

## Outcome

An obsolete HPO or MONDO ID gets the disease route's obsolete rule (`partial`, a notice, a next step to the stated replacement) on the phenotype sections, `get phenotype`, and the trial condition-ID lookup; the HPO redirect is read as a stated replacement; no route answers `complete` and empty, or searches the label "obsolete …".

## Why

Finding F9 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): held records under `complete` and empty.

## Evidence

- `biomcp get phenotype HP:0000057 diseases`: `complete`, 0; replacement `HP:0008665` returns 71. `get phenotype HP:0000057` is `failed`, `bad-reply`, and its `--fresh` step repeats the failure (j50379).
- `search trial --condition-id MONDO:0020668 --count-only`: `complete`, 0, after searching the label "obsolete spastic paraplegia 5B"; replacement `MONDO:0010047` finds 2.
- Ticket 1224 fixed the obsolete case on the disease route only; the ancestors route also handles it.

## Proof

- Proof: Outside-in cases on recorded replies: HP:0000057 (sections and plain get) and MONDO:0020668 (trial condition ID) each return `partial` with the replacement as a next step, and the step works.

## Starts from

- Starts from: The disease route's obsolete rule (ticket 1224), the phenotype sections and HPO adapter, `crates/biomcp-query/src/trial/condition.rs`.

## Keeps

- Keeps: Current IDs on every route.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/phenotype/`, `crates/biomcp-adapters/src/hpo/`, `crates/biomcp-query/src/trial/condition.rs`, phenotype and trial cases.
