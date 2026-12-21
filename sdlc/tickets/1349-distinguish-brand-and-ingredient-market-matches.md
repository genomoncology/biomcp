# 1349 — distinguish-brand-and-ingredient-market-matches

Status: COMPLETE.
Landed: ad8cfc3a752defb62e349ecf76eff9f1ef571e09

Milestone: 10

## Outcome

For a named drug markets lookup, the structured jurisdiction row tells the caller whether the requested name matched a source product. A related record found through an ingredient lookup is identified under the name actually searched. Preserve source product identity, including the product name and application number.

## Why

Drugs@FDA returns no exact US product for Hefiya or Zessly. Retrying with their ingredients selects Humira BLA125057 or Remicade BLA103772. The current US row reports a match for the name in the request; the different search is explained only in a source notice. [FDA response structure](https://open.fda.gov/apis/drug/drugsfda/understanding-the-api-results/) · [EMA Hefiya record](https://www.ema.europa.eu/en/medicines/human/EPAR/hefiya) · [EMA Zessly record](https://www.ema.europa.eu/en/medicines/human/EPAR/zessly).

## Proof

- Proof: replay an exact brand-name miss, an ingredient search that returns a different branded product, and a direct product match. Confirm the old structured result counts the fallback as a match for the requested brand. Verify the corrected result on CLI and MCP, including product name, count and application ID wherever a record is shown.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/markets/read.rs` and `drug/aliases/named_get.rs`. The December 1 FDA brand/active-ingredient searches returned HTTP 404 for both names. The ingredient searches returned applications for multiple products. BioMCP’s exact-ingredient filter selected the reference-product record in each case.

## Keeps

- Keeps: a verifiable route to the ingredient search, real market status of the selected record, direct brand and direct ingredient results, source failure reporting, and existing reply-size limits.

## Defers

- Defers: inferring that a differently branded product is the same US-licensed product. The sources own that relationship.

## Changes

- Changes: the drug markets row, its scope or follow-up guidance, and focused recorded cases. Follow [the API fidelity decision](../decisions/2026-12-01-review-answers-against-source-apis.md).
