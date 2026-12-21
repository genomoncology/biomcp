# 1449 — Family G uses BioData: protein, cell line, study and grant

Status: COMPLETE.
Landed: 9f44c580bdf712a0a340d22ab6a0c2116ad99947

## Outcome

Every content type of this family (protein, cell line, study and grant leftovers) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family G of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: STRING interactions, ChEMBL targets and cell records, cBioPortal sample, mutation, copy-number and structural-variant rows, and NIH grants are BioData records; `CellLineHeader` and `CellLineCard` hold `CellLineIdentity`. BioData half (S): about 13 small types, a new `grant` module. Core half (M): `protein/response.rs`, `cell_line/response.rs`, `study/response.rs`, `study/structural_variants.rs`, `response/recurrence.rs` (`RecurrenceStudy`), `response/grant.rs`; adapters `string_db`, `chembl`, `cellosaurus`, `cbioportal`, `nih_reporter`. JSON: unchanged. Collides with: nothing.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family G paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0039

## Notes

- BioData records used (paired BioData ticket 0039): `ProteinInteraction`, `InteractionEvidence`, `ProteinChemblTarget`, `CellLineIdentity`, `SourceRelease`, `CellLineChemblRecord`, `Study`, `StudySample`, `StudyMutation`, `StudyMutationAllele`, `StudyStructuralVariant`, `StudyCopyNumberCounts`, `Grant`, `GrantInstitute`, `GrantOrganization`, `GrantInvestigator`. The local copies are deleted.
- Review of the first handoff: BioData must not hold a second record for the cell line header or the recurrence study, and decision 4 lets reply JSON change before 1.0. So the cell line header flattens `CellLineIdentity` (accession, name, category, complete species and disease lists, age and sex); the card's age and sex now sit in its header. A search row or card whose Cellosaurus record lacks exactly one identifier name or a category cannot form that identity: the search row is refused, and the card is partial with no header; the missing field is named in problems as before. The recurrence reply's `study` is BioData's `Study`, read from the live study reply through the same catalog row mapper the study card uses.
- Species and disease lists are complete in JSON. The Markdown view shows the first three of each and says how many more the JSON reply and the identity section hold (`crates/biomcp/src/view/cell_line.rs`).
- Schema versions bumped for the changed replies: `biomcp.cell-line-page/9`, `biomcp.cell-line-card/10`, `biomcp.cell-line-filtered-page/3`, `biomcp.variant-recurrence/13`.
- Three types stay as wrappers: `CellLineHeader` (a `CellLineIdentity` plus the variation matches a filtered search pages), `CellLineCard` (its header plus the request echo, status, sections and release) and `StudyCopyNumber` (a `StudyCopyNumberCounts` plus the acquisition time).
- The cBioPortal adapter's own `Mutation` carrier is now BioData's `StudyMutationAllele`.
- The 28 field exceptions in the family's pending list are BioMCP's own values (echoes, paging, notes, reply status, snapshot and source identity, counts BioMCP computes). Each moved to `wrappers.txt` with its own reason. `chembl/records.rs` `Mechanism.0` and `Indication.0` needed no exception once they name the private wire row by path instead of through an alias.
- Conversion functions, one per source, each available without the fetch feature and called by the adapter's own mapping: `string_db::to_interactions`, `chembl::to_cells`, `cellosaurus::to_release`, `cbioportal::to_mutations`, `nih_reporter::to_grants`. For Cellosaurus the release is the record the conversion returns, because the cell line records depend on decoding that only the fetch build carries.
- Existing reviewed drops changed only their token context: the absent Cellosaurus species and disease lists, now read once into the identity for both header and card, and the refused accession text in the cell line `get`. Each is the same drop with the same audit reason; the frozen identities are retired from `adapter_value_ceilings.txt` and each is carried as a reviewed absence under its new site.
- The STRING and RePORTER parent modules gate their fetch-only children with attributes rather than `fetch!`, so they stay declaration-only parents.
- The synthetic study replies for recurrence (`tests/replies/variant/recurrence`, `tests/replies/variant/id-forms`) now carry the full field set of cBioPortal's single-study reply, with synthetic values, because the study mapper reads them.
- Search never reads age or sex (it asks Cellosaurus only for accession, names, category, species, diseases and variations), so `help search cell-line` offers only the fields search fills (`CellLinePage::ROW_FIELDS`, checked against a search header and against the adapter's search rows); `get cell-line` keeps age and sex (review fix).