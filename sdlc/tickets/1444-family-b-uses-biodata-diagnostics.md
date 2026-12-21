# 1444 — Family B uses BioData: diagnostics

Status: COMPLETE.
Landed: bfa017c5ff4e6a401e81fc9bdb3d2b339bb9b934

## Outcome

Every content type of this family (diagnostics) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family B of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: GTR, PMA, 510(k), device-recall and companion-diagnostic replies are BioData records in BioMCP wrappers. BioData half (M): rename `GtrTestVersion`'s native field names to BioData's own (decision 2) and add laboratory address, certifications, directors and URLs; add a 510(k) clearance record, a device recall record; keep `DeviceSubmission`. This renames existing fields, so BioData's PM orders it (the second consumer is unlikely to use it; confirm). Core half (M): `response/diagnostic.rs`, `device_recall.rs`, `diagnostic_companion.rs`, `gtr_relations.rs`; adapters `gtr`, `fda_pma`, `fda_510k`, `fda_device_recall`, `fda_cdx`. JSON: unchanged if decision 2 is taken as recommended. Collides with: nothing.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family B paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0034

## Notes

- BioData records now carry the reply content. `GtrHeader` (adds `gene_count`, `url`), `GtrCard` (adds `xml_release_url` and the sections), `DiagnosticPmaHeader` (adds `url`), `DiagnosticClearance` (adds `decision_reading`), `DiagnosticCandidate` (one BioData summary per source variant) and `CompanionDiagnosticRow` (adds `biomarker_negated` and the BioMCP-owned links) stay as wrappers. Each flattens its BioData record and is listed in the ratchet's wrapper file with a reason. `DeviceRecallCard`, `DiagnosticLaboratory`, `DiagnosticPmaRegulatory`, the GTR status, address and certification types, the GTR relation rows and the companion shared cells are deleted. BioData's records replace them.
- JSON field names and values are unchanged. In two places the key order shifts, because BioMCP's own fields now follow the flattened record: `gene_count` comes after `specimens` in GTR rows, and `decision_reading` comes last in 510(k) rows. Markdown sorts its keys, so it does not change.
- The GTR adapter decodes the report into a private `VersionRow` under the native column names. BioData's `GtrTestVersion` uses the reply names (BioData decision 3).
- Public conversions: `gtr::to_test_versions`, `fda_pma::to_submissions`, `fda_510k::to_clearances`, `fda_device_recall::to_recalls` and `fda_cdx::to_relations`. Each one builds without the fetch feature and has an arm in the convert example.