# 1574 — A shared label names the brand the user asked for

Status: OPEN.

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
