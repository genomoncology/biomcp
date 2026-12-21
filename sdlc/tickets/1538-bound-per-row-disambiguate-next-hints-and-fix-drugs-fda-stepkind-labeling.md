# 1538 — Bound per-row disambiguate next hints and fix Drugs@FDA StepKind labeling

Status: COMPLETE.
Landed: 1d1edfae473791427400f2ec99a606487e603f26

## Outcome

`openfda-label` search pages no longer repeat one `disambiguate` `next` entry per search row when IDs are already present in `items`, and unambiguous Drugs@FDA `approvals` and `label-history` replies no longer label follow-up actions with `kind: "disambiguate"`.

## Why

During the 1.0 persona review (`aa3b57a7`), `disambiguate` `next` hints accounted for 23,781 bytes across 56 calls (34% of the batch — up to 25% of reply bytes on `openfda-label` search pages via `crates/biomcp-query/src/drug/openfda_label/search_page.rs`, plus mislabeled `kind: "disambiguate"` hints in `crates/biomcp-query/src/drug/drugsfda/lookup.rs` when unambiguous).

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Omit or cap per-row `next` templates on search pages where every row ID is already in `items`, and use the appropriate non-disambiguate `StepKind` on unambiguous Drugs@FDA `approvals` and `label-history` replies.

## Starts from

- `crates/biomcp-query/src/drug/openfda_label/search_page.rs`
- `crates/biomcp-query/src/drug/drugsfda/lookup.rs`

## Keeps

Genuine disambiguation hints when a brand/name lookup actually ties across multiple records, and existing `next` schema shape.

## Proof

Outside-in replay tests confirm `openfda-label` search replies bound `next` cleanly and unambiguous Drugs@FDA `approvals` / `label-history` replies do not emit `kind: "disambiguate"`.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
