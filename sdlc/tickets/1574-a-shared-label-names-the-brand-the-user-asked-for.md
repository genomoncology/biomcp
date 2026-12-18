# 1574 — A shared label names the brand the user asked for

Status: COMPLETE.
Landed: 205de6def7d05d8d20911ba32bd48ff61c184219

## Outcome

A label reply for a brand that shares one label with another brand names the brand asked for and says the label also covers the other one.

## Why

On 10cdc3347, 2026-12-18, `biomcp get drug Rybelsus label --source openfda-label --label-section indications_and_usage` opens the right label, set 27f15fac-7d98-4114-a2ec-92494a91da98, which covers Rybelsus and Ozempic tablets. The reply's `identity.name` is `OZEMPIC`, with no name_resolution and no application number, so a reader would think the wrong drug came back. openFDA left this label's name tags empty.

## Starts from

- The DailyMed name lookup used when openFDA has no tagged label for the brand, and `identity` in `crates/biomcp-query/src/drug/openfda_label/`. 1568 added `dailymed::packaged_by`, which reads the products DailyMed lists for a set.

## Decisions

- PM decision 2026-12-18: take the product names from DailyMed's record for the set. `name` is the brand asked for when the set publishes it, and a notice names the other brands. Fill `application_numbers` only when a source states them.

## Keeps

- A label opened by set ID keeps the name its source publishes.

## Proof

- A recorded case for Rybelsus shows its own name and the notice naming Ozempic. A brand with a label of its own gets no notice.

## Defers

- Nothing.

Depends on: 1568

## Report

DailyMed's packaging endpoint (`GET /dailymed/services/v2/spls/{set}/packaging.json`) now supplies the set's distinct published product names for DailyMed-recovered labels (`crates/biomcp-query/src/drug/openfda_label/recovery.rs`) and untagged maker labels confirmed via DailyMed (`crates/biomcp-query/src/drug/openfda_label/untagged.rs`).

- `dailymed::product_names` reads the set's distinct `product_name` values (collapsed under `DrugNameMatch::identity_key` in publisher order), and `dailymed::packaged_by` returns the same list when it confirms the maker's labeler code so the 1568 path needs no extra request.
- `apply_products` sets `identity.name` to the brand asked for when DailyMed publishes it under the set (otherwise keeping openFDA's name or the first published product name, falling back to the DailyMed title and disclosing `"DailyMed product names could not be read for this set."` if packaging is unavailable or stale) and adds a source notice naming any other brands the set covers (`"This label also covers ..., which DailyMed lists under this set."`).
- `application_numbers` is left empty unless a source states it (e.g., `Filter::Application` or openFDA tags).
- Labels opened directly by SPL set ID bypass recovery and keep whatever openFDA publishes.
- Verified against live openFDA and DailyMed replies in `tests/cases/drug/label-shared-brand.yaml` (Rybelsus naming `RYBELSUS` with notice for `OZEMPIC`, single-brand Evkeeza with no shared-label notice, and direct set-ID read of `27f15fac-7d98-4114-a2ec-92494a91da98`), plus replay-mutation trials in `crates/biomcp/tests/runner/drug_label/untagged.rs` covering untagged shared brands, overriding openFDA `text_name`, and unavailable packaging. Added Gavreto's live `packaging.json` reply to `tests/replies/drug/label-currency/`.
