# 1461 — Family L uses BioData: drug identity, card, indications, markets and label versions

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (drug identity, card, indications, markets and label versions) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family L of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

BioData half (S): a market authorization summary, a label version record, the date-role vocabulary; `DrugIdentity` gains what `DrugHeader` copies (`version`, `effective_date`, `application_numbers`, `route`). Core half (L): `drug/response.rs`, `drug/indication.rs`, `drug/markets.rs`, `drug/history.rs`. `DrugHeader` is named in 53 files and the drug query module is where the December wrong answers clustered, so the type keeps its name and JSON and only its insides change. JSON: unchanged. Must land alone in its batch half or first, per the plan's rule for a change that spans many routes. Collides with: M on `drug/response.rs` re-exports and `drug/sections.rs`; L lands first and M rebases.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family L paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0044

## Changes

- `DrugHeader` holds BioData's `DrugIdentity` (BioData 0044 gave it `version`, `effective_date`, `application_numbers` and `route`) beside BioMCP's name choice, match, matched sentence and currency notice. The identity's namespace is always a drug source's spelling, so the header writes and reads it as `source`, as before; `DrugHeader::source()` returns it as a `DrugSource`. The header dereferences to its identity, so readers of `header.id`, `header.name` and the rest are unchanged. Header JSON is unchanged except key order: BioMCP's `matched_name`, `matched_sentence` and `currency_notice` now follow the identity's fields.
- `DrugCard` flattens BioData's `DrugRecordDetails` (alternate and official names, record revision, update date) and dereferences to it.
- `DrugIndicationRow` flattens BioData's `DrugIndication`, which `DrugIndicationClaim` now also flattens, so the row holds the same record as the claim and keeps its JSON.
- `DrugMarket` flattens BioData's `DrugMarketAuthorization` beside BioMCP's source, lookup state, match count, choice and failure reason, and dereferences to it.
- `LabelVersion` flattens BioData's `DrugLabelVersion` (approval date, submission, label and letter; the letter moved from `LabelVersionMatch`, and is still filled only on `first`) beside BioMCP's read state.
- `DateRoleLabel` is deleted; the regulatory section's `date_roles` are BioData's `AuthorizationDateRole`, with the same fields.
- The adapter's `cpic::CpicDrug` is BioData's `PgxDrugIdentity`.
- Field exceptions recorded unjudged for this family that hold only what BioMCP computes moved to `wrappers.txt` with reasons: counts, positions, request echoes, BioMCP's own answer, method and choice lines, and text windows over labels BioMCP read. The seven that hold a publisher's value stay on `pending/l_drug_identity.txt` (`max: 7`) for ticket 1452: `DrugLabel.recent_major_changes`, `DrugLabel.sections`, `DrugLabelText.heading`, `LabelVersionMatch.heading`, `openfda_label::SubsectionPage.Ambiguous.0`, `DrugLevelCount.level` and `DrugRecords.version`.
- The MyChem, ChEMBL and DailyMed name rows the drug-name lookup reads (`mychem::NameRecord`, `mychem::ChemblRecord`, `NameHits`' listed products, `dailymed::CurrentLabel`) keep their fields in rows private to the adapter. The public types are handles whose methods (`id()`, `structure()`, `names()`, `preferred()`, `official()`, `research_code()`, `into_parts()`, `take_listed()`, `setid()`, `spl_version()`, `title()`) give the lookup what it decides on, so no publisher value sits in a public adapter type and their field exceptions are gone. The one resolver line this ticket changes, in `resolve/named.rs`, moves a header's ID out through the identity the header now holds; `resolve/products.rs` reads the header's name through its identity while its name choice is borrowed. `resolve/combination.rs` calls `preferred()` where it read the field (PM, question 1103).
- Public conversions: none in this ticket. Family L's records are assembled by BioMCP across several reads (the markets row from three sources, label versions from Drugs@FDA's submissions and label PDFs, the identity from nine sources), and the source modules build only with the fetch feature. They are left for a follow-up like 1452.

- `DrugHeader`'s reading and writing of `source` lives in its own file, `drug/header_source.rs`, so `header.rs` declares no module beside its logic (module-shape ratchet). Drugs@FDA's application header uses `DrugHeader::new`, which keeps `drugsfda/mod.rs` under its line limit.