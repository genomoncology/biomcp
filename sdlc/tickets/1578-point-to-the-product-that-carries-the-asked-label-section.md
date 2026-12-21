# 1578 — Point to the product that carries the asked label section

Status: COMPLETE.
Landed: 1d303b6d1fb6cc6e6f04d06ee9cc1da026ac9495

## Outcome

Asking for a safety section by generic drug name never hides it because BioMCP happened to open a different product.

## Why

On dc7a0b3e9, 2026-12-18, `biomcp get drug fluorouracil label --source openfda-label --label-section boxed_warning` opens Efudex, a skin cream, and gives `"state": "empty"`. The injection label, FAVLYXA (set 1daf714b-704c-4bcc-b6e0-6f0eb2bfe66b), has a boxed warning. The reply is `partial` and its long `reason` lists the four FDA reference products with their routes, but nothing says the warning exists on one of them.

## Starts from

- `crates/biomcp-query/src/drug/label_choice.rs` and `label_reason.rs`.

## Decisions

- PM decision 2026-12-18: keep the written rule that no route or indication preference picks the label. When the name matches several FDA products and the asked section is empty on the one shown, check the same section on the other reference products already named, at most five, and add a notice naming those that have it, with route and set ID. Put their read commands first in `next`.
- If those checks fail or run out of time, the notice says the others were not checked. Never imply that no product has the warning.

## Keeps

- The chosen label, `partial`, and the single-product path with no extra calls.

## Proof

- Recorded case for fluorouracil naming FAVLYXA, one drug where no product has the section, and a failed check.

## Defers

- Combining sections from several labels in one reply.

Depends on: 1568

## Report

Reproducing `get drug fluorouracil label --source openfda-label --label-section boxed_warning` against `origin/main` (78c4532eb) showed that `crates/biomcp-query/src/drug/label_elsewhere.rs` already runs one `openfda_label::search_names_carrying` lookup when the chosen label lacks the asked heading and multiple labels share the name, appending a count (`23 of the 41 labels...`) to `result.hint` and pushing five UUIDs to `next`. However, it did not identify which of the other named FDA reference products carry the section, added no `sources[].notices` entry naming FAVLYXA (with route and set ID), sorted `next` purely by effective date (so a newer generic ANDA displaced FAVLYXA from `next[0]`), and emitted no source notice when the check failed.

Updated `crates/biomcp-query/src/drug/label_elsewhere.rs` to:
- Match the carrying labels from the existing `search_names_carrying` search against the other FDA products named by `label_choice::analyse` (at most five), adding zero extra HTTP calls on any path and keeping the single-label path untouched.
- Emit a `SourceNotice::RequestGuidance` on `openfda-label` naming each carrying product with route and set ID (e.g. `FAVLYXA (INTRAVENOUS, set 1daf714b-704c-4bcc-b6e0-6f0eb2bfe66b)`), and prepend their section read commands first in `next` ahead of any non-reference labels.
- Emit a `SourceNotice::RequestGuidance` on `openfda-label` saying the other FDA reference products (or FDA products / labels) could not be checked whenever the check fails or runs out of time, never implying no product has the section.
- Added recorded CLI and MCP proof cases for `fluorouracil` and `tazarotene` (no product has `boxed_warning`) in `tests/cases/drug/label-product-section.yaml` and mutated-replay cases for a failed check, a newer generic label, and multiple carrying reference products in `crates/biomcp/tests/runner/drug_label/product_section.rs`.
