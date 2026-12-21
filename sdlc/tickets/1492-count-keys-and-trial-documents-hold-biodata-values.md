# 1492 — Count keys and trial documents hold BioData values

Status: COMPLETE.
Landed: c8b995702a12779ceb5dc11992c917fffcdfc495

## Outcome

Ticket C4 in core's `sdlc/records/2026-12-12-closing-classification.md` is done: every line that record assigns to C4 has left its pending list, and the pending list for C4 is empty. Each field holds the BioData value or record the record names, flattened so reply JSON is unchanged except where the record names a change. Reply schema majors rise only where `make schema-release-check` says so.

## Why

The 1.0 release has no one-off data models outside BioData (Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem"), and the content-type guard must reach zero pending entries.

## Starts from

The record's C4 section (Outcome, Starts from, Touches) and its per-entry lines, and the PM decisions at its top. The BioData values come from the BioData closing ticket, which lands first; pin its tip while developing.

## Keeps

Every reply's JSON field names and values, except where the record names a change. Every existing case expectation. No check, limit or allow list loosened. A publisher value BioMCP doesn't recognise is kept as text. A `wrappers.txt` line only with its own reason.

## Proof

The content-type ratchet with this ticket's list at 0. `make schema-generate` leaves no diff. The cases of each touched family. The fast check.

## Built

Pins BioData `f61a7d14b5a3cc8b42e3f5763354fd4a2a8f20df` (biodata-public/0053) in Cargo.toml, Cargo.lock and deny.toml. The ten C4 lines leave `pending/z4_count_trial.txt` (now `max: 0`), and `PENDING` for it is 0.

- `DiagnosticProductCodeCount` is now `biodata::DeviceProductCodeCount` under its old name, as family A did with `FaersReactionCount`; its `aggregate` line leaves `wrappers.txt` because core no longer declares the type. `DiagnosticProductCodeCounts` stays the aggregate wrapper. The whole row is BioData's record, so openFDA's per-code `count` comes from BioData beside its key too; it no longer passes only as an allowed field name (PM audit note).
- `TrialSiteCount` flattens `biodata::TrialLocation` beside BioMCP's `trials` count. Its schema keeps only facility, city and country (1468's narrowing) and keeps the facility a required string, since the counter keeps only sites that name one. Flattening inlines BioData's site schema, so the trial-page schema also carries its unused site definitions (`TrialContact` and the rest), as 1468's narrowed article rows did; the reference pages list them under Shared types. `TrialLocation` is not `Eq`, so `TrialSiteCount`, `TrialSiteCounts` and `TrialPage` drop `Eq`.
- `PgxPhenotypeRows.phenotype` and the CPIC adapter's `PhenotypeList.phenotypes` hold `biodata::PgxPhenotype`.
- `TrialDocumentText` flattens `biodata::TrialDocumentCover { version }` beside the document (PM decision q1572).
- `TrialDocumentSaveQuery` moves to `query/trial_document.rs` beside `TrialDocumentGet` and is listed as `request` with its own reason.
- No site family rule is added: `device-product-code-count`, `pgx-phenotype` and `trial-document-cover` already match the diagnostic, pharmacogenomics and trial rules. The pinned BioData also holds C3's four `source-*` values; at the PM's word this ticket adds 1491's own `sharedKeys` line for them, character for character, so the identical additions merge cleanly in the batch.
