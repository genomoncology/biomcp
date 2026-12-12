# 1493 — Variant normalization, author lists, supplement sheets and adapter helpers leave the closing list

Status: COMPLETE.
Landed: 4fbbb86928f610790b718901f3925aac681f3edc

## Outcome

Ticket C5 in core's `sdlc/records/2026-12-12-closing-classification.md` is done: every line that record assigns to C5 has left its pending list, and the pending list for C5 is empty. Each field holds the BioData value or record the record names, flattened so reply JSON is unchanged except where the record names a change. Reply schema majors rise only where `make schema-release-check` says so.

## Why

The 1.0 release has no one-off data models outside BioData (Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem"), and the content-type guard must reach zero pending entries.

## Starts from

The record's C5 section (Outcome, Starts from, Touches) and its per-entry lines, and the PM decisions at its top. The BioData values come from the BioData closing ticket, which lands first; pin its tip while developing.

## Keeps

Every reply's JSON field names and values, except where the record names a change. Every existing case expectation. No check, limit or allow list loosened. A publisher value BioMCP doesn't recognise is kept as text. A `wrappers.txt` line only with its own reason.

## Proof

The content-type ratchet with this ticket's list at 0. `make schema-generate` leaves no diff. The cases of each touched family. The fast check.

## Report

- **Normalization (PM: content).** `NormalizationResult` flattens BioData `HgvsNormalization` (normalized, corrected, mappings, version, hgvs, fits); the core `NormalizationField` and `TranscriptFit` are gone and the adapters build `HgvsNormalizationField` and `HgvsTranscriptFit`. `NormalizationMessage.text` holds BioData `HgvsNormalizationMessage` (BioData 0055, filed for this); category, code and the two totals stay in core. Reply JSON keeps every key; the flattened keys now sit before `total_mappings`.
- **Article evidence.** `EvidenceContext.text` holds BioData `CitationContext` (its schema stays a non-empty string). `EvidenceParagraph` flattens BioData `ArticleParagraph`: the key stays `markdown`, `references` stays empty and is left out of the schema, so the reply schema is unchanged.
- **Authors.** `AuthorPublication` flattens BioData `AuthorList`; the key stays `authors` and keeps its description about bounding.
- **Supplement sheets.** The adapter's `Sheet` holds BioData `SupplementSheet` and its rows as `SupplementSheetRow`; the adapter `Row` is gone. The adapter admits each sheet name once with `Text::from_source`, so control characters show as visible escapes instead of the overview silently leaving that sheet out. BioData's `SupplementSheet` requires a name, so a sheet the file names with no text keeps its rows with no `SupplementSheet`: the overview lists the named sheets and reports `sheets.N.name` as a `value.unknown` problem, and a search reads the unnamed sheet's rows, which carry no `sheet` (case `article/supplements/synthetic-unnamed-sheet`). Before, the overview left that sheet out silently and a row read of the file failed as a bad reply. The overview's optional-drop allowance in `adapter_value_audit.json` and its ceiling go with it; the adapter's empty-name branch is a reviewed absence (`adapter_values.rs`), since the sheet's rows stay and the overview reports it. A sheet name with surrounding spaces is now matched by its trimmed name.
- **Helpers.** `VariantGetQuery` moved to `query/variant_query.rs` and is listed as `request`. `CurationLookup::Expanded.root` and the OLS `Descendants.root` hold BioData `Curie`. `NativeText` is `pub(crate)`, so it leaves the scan.
- **Lists.** `pending/z5_variant_author.txt` is at `max: 0`. `wrappers.txt` loses the lines for the deleted types and `Descendants.root`, moves `VariantGetQuery`, and lists `NormalizationResult` and `NormalizationMessage` as section holders.
