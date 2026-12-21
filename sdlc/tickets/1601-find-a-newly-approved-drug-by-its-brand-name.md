# 1601 — Find a newly approved drug by its brand name

Status: COMPLETE.
Landed: 07753608d454188b27738e595d2ea51710e99d2f

## Outcome

A drug FDA approved this month is found by its brand name in Drugs@FDA.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get drug Khondaya approvals --source drugsfda` is `absent`, and `get drug Khondaya markets` says there is no US record. `get drug BLA761479 approvals` answers, with approval on 2026-12-14. openFDA's record has `products: null` for now, and its `openfda.brand_name` is KHONDAYA. BioMCP searches only `products.*`.

## Starts from

- `selector` in `crates/biomcp-adapters/src/drugsfda/search.rs` and `search_names` in `drugsfda/mod.rs`.

## Decisions

- PM decision 2026-12-19: also match openFDA's own brand and generic name fields on the same record. Prefer a product match when both exist.
- When a name still finds nothing and a label for it states an application number, `next` offers that number.

## Proof

- Cases for a record with no products, an ordinary brand, a generic name with many applications whose results must not change, and `markets`.

## Defers

- Nothing.
