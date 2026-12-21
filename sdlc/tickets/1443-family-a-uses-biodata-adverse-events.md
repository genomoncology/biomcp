# 1443 — Family A uses BioData: adverse events

Status: COMPLETE.
Landed: c7ca7d2ef12ab1f5192160f27cd3a6a74d3731bc

## Outcome

Every content type of this family (adverse events and vaers) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family A of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: FAERS and MAUDE replies carry BioData's `FaersDrug`, `FaersReaction`, `MaudeDevice`, `MaudeNarrative` and report heads, VAERS replies carry a BioData count table, and no `_label` field remains. BioData half (S): type the patient sex, age unit, reporter qualification, drug role, action taken and reaction outcome codes as `FaersSeriousness` was typed (native code kept); split a report head from `FaersReport` and `MaudeReport` so a card can hold it without the row lists; add `adverse_event::vaers` (4 types; cells stay text maps). Core half (M): `adverse_event/response.rs`, `adverse_event/response/rows.rs`, `adverse_event/vaers.rs`; `crates/biomcp-query/src/adverse_event_maude/rows.rs`; adapters `faers`, `maude`, `vaers`. JSON changes: the seven `_label` fields are replaced by BioData's typed code objects; `model` and `catalog` become `model_number` and `catalog_number`; narrative rows gain `kind_code`. Everything else keeps its name. This completes 1394's written outcome. Collides with: nothing in this wave.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family A paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0033

## Notes from the build

- BioData: pinned at the paired BioData ticket's branch commit (see the handoff). BioData types the seven FAERS codes as code and meaning pairs (`FaersSerious`, `FaersSex`, `FaersAgeUnit`, `FaersQualification`, `FaersDrugRole`, `FaersActionTaken`, `FaersReactionOutcome`), splits `FaersReportHead` and `MaudeReportHead` from the reports (flattened, so the report JSON is unchanged), adds the case event date to the FAERS head, and adds `VaersTable`, `VaersRow`, `VaersScope`, `VaersNotice` and the `VaersCell` text map.
- Moved: `AdverseEventPatient`, `AdverseEventReporter`, `AdverseEventUnmappedCode`, `VaersRow`, `VaersNotice`, `VaersScope` and `VaersCell` are deleted; the adapter's `Extras` is deleted (the case event date is in BioData's head, and an off-list age unit keeps its code in the typed unit).
- Kept as wrappers, each holding the BioData value under `#[serde(flatten)]`: the FAERS and MAUDE cards (report head plus row counts, links and sections), the four row types (BioData row plus its absolute index; the drug row also holds identifier list sizes), and `VaersSummary` (a page of the table plus BioMCP's interpretation line).
- `AdverseEventHeader` holds BioData's `AdverseEventReportSummary` (`id`, `version`, `serious`, `event_type`, `first_received`) flattened beside BioMCP's `source`, so search rows and section pages keep their field names and the header has no field exceptions. Its JSON now lists `source` after the summary fields.
- `AdverseEventReactionCount` is BioData's `FaersReactionCount`, re-exported under the old name; its `term` and `count` come from openFDA's count reply.
- JSON changes beyond the Scope's list, forced by holding the BioData head: the FAERS card's `first_received` and `first_received_format` are now `received` and `received_format`, and both cards carry `report_id` beside the header's `id`. The cards leave out the head's `report_version`, `serious` (FAERS) and `event_type` (MAUDE), which the header already carries, so a card states each value once; the card schemas say so on each of those properties. `unmapped_codes` is gone: a code off openFDA's list keeps its code with the meaning `unrecognized`. Narrative rows give the text type as `kind_code` in place of `type`. An age with an off-list unit now keeps its number instead of being dropped with a problem.
- The pending list's field exceptions are judged, not moved to BioData: the identity-count and received-count fields and the reaction-count list's `limit_reached` are aggregates BioMCP computes, `drug_index` and `records` page a BioData list, and `Detail.report_url` was renamed `url` (a consumer word). Each has a line and reason in `wrappers.txt`.
- The FAERS snapshot key moved to `faers/3`, because the saved report's codes changed shape.
- `vaers::to_table` is the new conversion function; `faers::to_report` and `maude::to_reports` already existed.

## PM decisions

- Question 460 (card and header shape): the cards hold BioData's report heads, and the header holds a BioData summary record with the identity-line fields under their current names, not field exceptions that copy publisher values.
- After the first review: `AdverseEventHeader` holds BioData's `AdverseEventReportSummary` flattened and drops the `version`, `event_type` and `first_received` exceptions; `AdverseEventReactionCount`'s `term` and `count` are publisher content from openFDA's count reply, so BioData's `FaersReactionCount` holds them; a changed shape always gets a new schema version, so `FaersAgeUnit` (and the BioData records whose JSON changed with it) move to version 2; the VAERS `rows` description keeps `--sort reports` and paging; the card schemas say `report_version`, `serious` and `event_type` are not present on the card (wording "Not present on the card" from the landing fix-up).

## Seen while landing

- A FAERS `--drug-role suspect` search with no receipt window comes back partial (`out-of-scope`) on main and on this branch alike: openFDA cannot require the suspect code and the drug name on the same drug entry, so BioMCP checks each candidate report and refuses above 100 candidates (vemurafenib 12,042; pembrolizumab 108,984), suggesting a one-day window. Dated searches work (vemurafenib January to March 2025: 42).