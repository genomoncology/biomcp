# 1568 — Find the maker's label when openFDA left its name tags empty

Status: COMPLETE.
Landed: 4db5dc9d90eed63ea6c4bb0a82c0c05399f1766c

## Outcome

`get drug <brand> label --source openfda-label` returns the original packager's current label when openFDA left that label's `openfda` tags empty, instead of a repackager's older copy marked complete.

## Why

Reproduced on 10cdc3347, 2026-12-18. `biomcp get drug Wegovy label --source openfda-label --label-section recent_major_changes` returns set f5e548d0-cc79-4c34-a3f5-e20a5b8b6564 (A-S Medication Solutions, version 6, effective 2024-04-23), status complete. Novo Nordisk's set ee06186f-2aa3-4990-a760-757579d8f77b (version 19, effective 2026-06-18) is in openFDA but its `openfda` object is empty, so it has no brand name, manufacturer or application number there. The older label still lists a suicidal-ideation warning removed in February 2026. Ozempic has the same fault: it returns a repackaged copy, 42bdd912, while Novo's sets adec4fd2-6858-4c99-91d4-531f5f2a2d79 and 27f15fac-7d98-4114-a2ec-92494a91da98 have empty `openfda` objects.

The recovery from 1107 searches openFDA by application number, which is in the same empty object, so it cannot find these labels.

## Starts from

- `crates/biomcp-query/src/drug/label_choice.rs`: `recover`, `find_holders`, `original_packagers`, `repackaged_application`.
- `crates/biomcp-adapters/src/openfda_label/search.rs` already searches `spl_product_data_elements`. `search=spl_product_data_elements:"wegovy"` returns both Wegovy sets.
- `tests/cases/drug/label-holder-recovery.yaml`.

## Decisions

- PM decision 2026-12-18: when every brand match is a repackaged copy and the application search finds no original packager, look for untagged labels whose product data names the same brand. Confirm the packager and application from a published source (for example the DailyMed record for that set ID) before preferring one. Never infer them from the name alone.
- PM decision 2026-12-18: if no original can be confirmed, keep the copy, but the reply must be partial and say that it is a repackager's copy, give its date, and name any newer untagged set ID found.

## Keeps

- An explicit set ID still returns that label. Brands already found on an original packager's label make no extra request.

## Proof

- Recorded cases for Wegovy and Ozempic select a Novo Nordisk label and fail on current main.
- A case where the untagged label cannot be confirmed returns partial with the notice.
- A case where another company's untagged label mentions the brand does not select it.

## Defers

- Untagged labels for brands that have no tagged copy at all: note in the report whether the same lookup covers them cheaply.

## Report

When every brand match is a repackaged copy under one application and that application has no tagged original, the label lookup now searches openFDA for labels without name tags whose product data begins with the brand. It accepts one only when DailyMed lists the set under the copies' application and publishes the brand there under the labeler code openFDA gives on the copies (`original_packager_product_ndc`). Wegovy now opens ee06186f version 19 and Ozempic opens adec4fd2 version 20, both `complete`.

When nothing is confirmed, the copy is kept as `partial`, with notices that it is a repackager's copy, its effective date, and the newer untagged set IDs. This also covers a tagged original that could not be read.

- 27f15fac, named in Why as a second Ozempic label, is the tablets label for Rybelsus and Ozempic under NDA213051, not NDA209637. The Ozempic reply names it in a notice and stays `complete`.
- A brand's lone copy skips the Drugs@FDA reference check, so after a recovery the check runs once, or the reply would wrongly say no label is a reference drug.
- The labeler code, not the whole product NDC, is compared, because an old copy can name a product its maker no longer lists.
- Not covered: copies spread over several applications. They stay `partial` as several products, without the new notices.
- Deferred brands with no tagged copy: the existing DailyMed name lookup already reads the label when DailyMed lists exactly one set for the name. With no copies there is no original packager NDC to confirm against, so this lookup does not carry over as is.
