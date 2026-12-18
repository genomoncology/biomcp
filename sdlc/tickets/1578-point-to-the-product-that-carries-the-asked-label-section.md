# 1578 — Point to the product that carries the asked label section

Status: OPEN.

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
