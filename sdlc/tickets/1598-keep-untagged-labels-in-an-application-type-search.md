# 1598 — Keep untagged labels in an application type search

Status: COMPLETE.
Landed: c89b93dc27f5026a709f4ea93b14a7f656b1fe17

## Outcome

Filtering FDA label searches by application type never hides a matching label without saying so.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `search drug --source openfda-label --mechanism-of-action CD3 --limit 50` returns 21 labels. Adding `--application-type bla` returns `complete` with 17. A reviewer found the missing four are Lynozyfic, Lunsumio Velo, Kymriah and Breyanzi, all biologics whose openFDA record has no name tags. In case `cd3-bispecific-rems` three setups first reported seven products; the answer is eight. Our skill file teaches this filter.

## Starts from

- `crates/biomcp-adapters/src/openfda_label/search.rs` and ticket 1568, which fixed the same gap for `get`.

## Decisions

- PM decision 2026-12-19: when the filter excludes labels only because openFDA gives them no application tags, list them after the confirmed rows, marked as application type not stated, and count them separately.
- Show a name for an untagged row from its own product data when it has one. Never infer its application type.

## Proof

- Cases for the CD3 search with and without the filter, a search with no untagged match, paging across the two groups, and MCP.

## Defers

- Looking up the application type of untagged labels in DailyMed.
