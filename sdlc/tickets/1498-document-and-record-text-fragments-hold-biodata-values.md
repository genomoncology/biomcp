# 1498 — Document and record text fragments hold BioData values

Status: COMPLETE.
Landed: e7684521ba44fe596161f9772cfc532a9283143c

## Outcome

Ticket D2 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) is done. Each field it lists holds the BioData value the BioData audit batch adds, so it no longer passes the content-type guard by its name alone. Reply JSON is unchanged.

## Why

Publisher text lives in BioData, and no field holds it under an allowed name. Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem."

## Starts from

The record's D2 entry (fields, BioData additions, touches, order) and its PM decisions. Branch after the closing ticket that owns your files has landed, as the entry's "Order" line says.

## Keeps

Reply JSON field names and values; every case expectation; no check, limit or allow list loosened; an unknown publisher value is kept as text.

## Proof

The ratchets; `make schema-generate` with no diff; the cases of each touched family; the fast check.

## Built

Pins BioData `bfb4c3f9ba7177b37c3c34a85959973c92bcccaa` (biodata-public/0056, which holds 0053 and 0055) in Cargo.toml, Cargo.lock and deny.toml. `SourceRecord.url` was taken by 1491, so it is not here.

- `PdfText.text`, `PdfTextHit.text`, `TrialDocumentHit.text` and the PDF reader's `Embedded.text` hold `biodata::DocumentText`. `pdf::whole` and `pdf::label` return the same value, so the whole text is never copied to change its type.
- `DiagnosticRegulatoryFragment.text` holds `biodata::PmaApprovalOrderText`; its schema stays a non-null string when present, as before.
- `NciTextPage.text` holds `biodata::NciTrialText`, both for the trial page's summary window and the NCI card's summary.
- `OncokbVariantRecord::Text.text` holds `biodata::OncokbText`.
- All four are BioData's transparent text values over `Box<str>`, so empty and whitespace-only text is kept as before and each serializes as the same bare string.
- The pinned BioData gives `SupplementFile` an optional `url` (for D3); the JATS supplement reader sets it to none, so supplement replies are unchanged; the article-cards schema gains the optional field and its `SupplementUrl` definition.
- Site family rules: `document-text` joins the shared keys (FDA PMA, Drugs@FDA and trial documents use it); the article rule gains `supplement-cell-text` and `supplement-url`, which the pinned BioData holds for D3. No `wrappers.txt` line is added.

## Checked

- Job blue:305 built main (`8670020`) and this branch and ran the diagnostic, trial, drug label-history, supplement-purpose, approval and retry, typed MCP, OncoKB and NCI cases on both with transcripts (360 cases each, all passing): 1,270 of 1,271 recorded replies are byte-identical; the one difference is the fetch time of a `--record` run. Twelve replayed calls (PMA regulatory, PMA summary read and find, Drugs@FDA letters and supplement purpose, label history, trial SAP read and find, NCI summary and whole trial) give identical JSON and Markdown from both binaries.
- The same job regenerated the reply schemas and site schema pages (`schema-release-check` passes with no version rise), and ran the ratchets, the adapter PDF tests, the touched query tests, the type tests, the docs check and `make site-build`, all passing. Its lint stage found `drugsfda::purpose::read` one line over the function limit; the follow-up commit shortens it.
