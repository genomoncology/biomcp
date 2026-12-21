# 1490 — Drug replies hold BioData for their last publisher fields

Status: COMPLETE.
Landed: dd49fc5180970b7345b9ef4bf0b99f29a1818a4c

## Outcome

Ticket C2 in core's `sdlc/records/2026-12-12-closing-classification.md` is done: every line that record assigns to C2 has left its pending list, and the pending list for C2 is empty. Each field holds the BioData value or record the record names, flattened so reply JSON is unchanged except where the record names a change. Reply schema majors rise only where `make schema-release-check` says so.

## Why

The 1.0 release has no one-off data models outside BioData (Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem"), and the content-type guard must reach zero pending entries.

## Starts from

The record's C2 section (Outcome, Starts from, Touches) and its per-entry lines, and the PM decisions at its top. The BioData values come from the BioData closing ticket, which lands first; pin its tip while developing.

## Keeps

Every reply's JSON field names and values, except where the record names a change. Every existing case expectation. No check, limit or allow list loosened. A publisher value BioMCP doesn't recognise is kept as text. A `wrappers.txt` line only with its own reason.

## Proof

The content-type ratchet with this ticket's list at 0. `make schema-generate` leaves no diff. The cases of each touched family. The fast check.

## Report

- Branched from ticket 1489's accepted tip. Pins BioData `f61a7d14b5a3cc8b42e3f5763354fd4a2a8f20df` (main, with BioData ticket 0053) in `Cargo.toml`, `Cargo.lock` and `deny.toml`.
- `DrugFdaCandidate` keeps `id` and `identity` and flattens `biodata::DrugFdaApplication` (`name`, `products`, `latest_submission`, `original_approval`). `name` now follows `identity` in the object; no key or value changes.
- `DrugFdaSupplementPurpose::Unavailable` flattens `biodata::DrugFdaLetterReference` (`document_id`, `url`), so the keys stay `document_id` and `url`. The letter's `url` moves with `document_id` (PM, after an audit): it is Drugs@FDA's link and passed the guard only because `url` is an allowed field name.
- `DrugSafetySignalPage` flattens `biodata::DrugSafetySignalReport` (`caution`). FDA's wording moved from a constant in the query crate to `fda_signals::report()` in the adapter, the source's own module, which the signals search and the conversion example both use. The wording is the same on every quarterly report, so it reads no page. The example's `fda-safety-signals` arm now prints `{"report": {"caution": ...}, "signals": [...]}`; `fda_signals::to_signals` is unchanged.
- `DrugLabelExcerpt` flattens `biodata::DrugLabelTableContext` (`table_header`, `table_caption`), in the same key order.
- `DrugLabelPart` flattens the `biodata::DrugLabelOutline` the label body already held, instead of copying its two fields out; `recent_major_changes` and `sections` now sit together after `label_section`. Their schema descriptions are BioData's.
- `pending/z2_drug.txt` is at `max: 0` with no lines and its `PENDING` number is 0. No `wrappers.txt` lines were added. The four new BioData keys all start with `drug-`, so the site's existing drug family rule places them; no site rule was added.
- Reply JSON keys and values are unchanged; only descriptions moved to BioData's wording. `make schema-generate` and the site's reference pages were regenerated in a job and committed; `make schema-release-check` passed with no major rise.
- The site build's BioData step places the four new `drug-*` keys. On this branch alone it still refuses the four `source-*` keys from BioData 0053 that closing ticket C3 places; with those four placed for the run only, `make site-build` passed in the second job (m5:844). The fast check (m5:850) failed only there, so, on the PM's word, this branch adds 1491's own sharedKeys line for the four keys, character for character, in its own commit, so the identical lines merge cleanly in the batch.
- The caveat check first went into `crates/biodata-convert-example/tests/drug_replies.rs`, which put the file over its line limit, so it was taken out. The drug case `tests/cases/drug/fda-safety-signals.yaml` already asserts the exact `caution` text, and the second job runs the example on the saved index and table to show it.
