# 1428 — brand-product-listings-in-get-drug

Status: COMPLETE.
Landed: 09cfd5a6fc9fbf450c5c36eed414749089963f30
Opened as: 2026-12-09. Release-blocking.

Milestone: 10

## Outcome

When MyChem's product listings name a brand's ingredients, `get drug` uses them: `get drug "Excedrin Migraine"` is `partial` naming acetaminophen, aspirin and caffeine, not `absent`. Excedrin PM and other brand-plus-suffix names follow the same rule. A brand no source lists stays `absent`.

## Why

The 1426 review (`sdlc/records/1420/resolver-design.md`, "1426 review") found the brand check never reads MyChem's product listings, so a brand the source does name answers `absent`. That is a wrong proxy answer (Ian, 2026-12-08: fix proxy bugs).

## Proof

- Proof: saved-reply case for Excedrin Migraine and Excedrin PM, failing on main; live sweep of brand groups; `make landing-gate`.

## Starts from

- Starts from: the brand check in `crates/biomcp-query/src/drug/resolver.rs` and the MyChem product rows used by 1420's Drugs@FDA product rule.

## Added from the 1416 review

- `search adverse-event Advil` and `search adverse-event Tylenol` (ibuprofen, acetaminophen) are `partial` on main because the name lookup regularly exceeds its 8-second budget for very common over-the-counter drugs (cold cache: drug record alone 4.5–7.8 s). Make the lookup fit the budget for these names (fewer or smaller reads, or reuse of the `get drug` record) so they settle `complete`; keep `partial` with the reason when a source is really slow. Proof: the three unsettled ibuprofen/acetaminophen sweep groups settle.

## Added from the 1416 review (2026-12-09)

Six drug sweep groups fail on main since 1426 (j59341, j59343): `drug.drugsfda.get`, `drug.get.tdxd`, `drug.get.sacubitril-valsartan`, `drug.get.vemurafenib-codes`, `drug.get.pembrolizumab-codes`, `drug.get.daratumumab-code`.
- RG7204 and MK3475 now resolve correctly; remove their `refused` markers in `tests/same-question-sweep.json`.
- `get drug "NDA 021588"`, `T-DXd`, `LCZ696` and `JNJ-54767414` now say `absent` while the drug's other names open the record. Where a source carries the name (Drugs@FDA application number, ChEMBL/MyChem synonyms and research codes), resolve through it; only a name no source carries stays `absent`. Proof: the six groups agree live.
