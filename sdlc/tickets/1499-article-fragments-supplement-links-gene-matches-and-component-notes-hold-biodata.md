# 1499 — Article fragments, supplement links, gene matches and component notes hold BioData values

Status: COMPLETE.
Landed: 3598f207042e1deb8f08d8bc0be227f883d5b485

## Outcome

Ticket D3 in core's `sdlc/records/2026-12-12-allowed-name-audit.md` (section 4) is done. Each field it lists holds the BioData value the BioData audit batch adds, so it no longer passes the content-type guard by its name alone. Reply JSON is unchanged.

## Why

Publisher text lives in BioData, and no field holds it under an allowed name. Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem."

## Starts from

The record's D3 entry (fields, BioData additions, touches, order) and its PM decisions. Branch after the closing ticket that owns your files has landed, as the entry's "Order" line says.

## Keeps

Reply JSON field names and values; every case expectation; no check, limit or allow list loosened; an unknown publisher value is kept as text.

## Proof

The ratchets; `make schema-generate` with no diff; the cases of each touched family; the fast check.

## Built

Pins BioData `bfb4c3f9ba7177b37c3c34a85959973c92bcccaa` (biodata-public/0056, which holds 0053 and 0055) in Cargo.toml, Cargo.lock and deny.toml. The pin lines, the JATS supplement reader's `url: None` and the site family rules (`document-text` shared; `supplement-cell-text` and `supplement-url` in the article rule) are copied character for character from 1498, so the two branches merge cleanly.

- `CellFragment.text` holds `biodata::SupplementCellText`, which keeps the cell text exactly, empty included.
- `pmc_oa::Supplement.url` is gone: the PMC OA reader puts the file's link in the BioData `SupplementFile.url` it matched. The link is the listed object's public https address. PMC lists `s3://pmc-oa-opendata/PATH?md5=...`, and the reader keeps the path and md5 and writes the bucket's https host (`crates/biomcp-adapters/src/pmc_oa/location.rs:10-13` checks the listed address, `crates/biomcp-adapters/src/pmc_oa/supplement.rs:39-48` writes it). This is the same link `article supplement` already returned. The JATS reader has no link and keeps `url: None`.
- `SupplementContent.url` holds `biodata::SupplementUrl`, filled from that `SupplementFile.url`; its schema keeps `format: uri`.
- `GeneHeader.match` and both `GeneResolution` arms hold `biodata::GeneMatch { kind, text }`. `gene_discovery::Match` stays only as a wrapper holding that `GeneMatch` under `serde(flatten)`, with no field of its own, so the published `biomcp.gene-match/2` contract stays (BioData publishes `GeneMatch` at `/1`, and the schema check refuses a lower major or a removed released contract). It goes at that contract's next major version (PM, question 1765).
- `VariantComponent.note` holds `biodata::VariantComponentNote`.
- `jats::parts::Row.text` is gone. The query crate reads part rows (saves, text find, part excerpts), so the audit's non-`pub` option does not apply, and BioData 0056 adds no value for it. A row now holds only BioMCP's offsets into its BioData body row (`source_row`, `start`, `end`), and readers take the text through `jats::Body::fragment`, so no field holds a copy of publisher text (PM, question 1687).
- `wrappers.txt`: adds `Row.start` and `Row.end` (byte offsets BioMCP cut for the part bound: a text window); rewords the `gene_discovery.rs::Match` type line to say it holds only `GeneMatch` for the published contract. No pending line or publisher value is added.
- The one intended reply change (PM, questions 1687 and 1692): `get article ID supplements` gains the optional `url` on each file the reader matched to PMC's list. `tests/cases/article/supplements/file-list.yaml` now checks both links, and that `article supplement 28944238 MGG3-5-553-s001.pdf` returns the same link string as `get article 28944238 supplements` for that file (reviewer).

## Checked

- Job 947 on the build host, on the merged tip, built main (`a0d9f2b`) and this branch and ran the article, gene, variant and typed MCP cases on both with transcripts (353 cases each, all passing): 1,353 of 1,354 recorded replies are byte-identical. The one difference is the intended one: `get article 28944238 supplements` gains each matched file's `url`. Those cases include the supplement fragments (`synthetic-match-first`), unsupported-file and sheet reads, text find and part reads, gene searches and resolutions with matches, and the MyVariant component cases.
- Job 578 on the overflow host (the tip before the main merge) replayed 25 commands directly with both binaries in JSON and Markdown. Saves are byte-identical (the saved article text and supplement file have the same hash from both), and so are `--part 1` to `--part 3`, both `--find` reads, the supplement `--find`, `--rows` and `--variant` reads, the gene searches, and both component replies. Some calls on that host failed on both sides with the host's cache-busy error (ticket 1503); the cases there were not read for that reason.
- The same jobs regenerated the reply schemas and site schema pages. `schema-release-check` passes with no version rise. `biomcp.gene-match/2` keeps its `$id`, properties, types, required list and `$defs`. Only its two field descriptions change, to BioData's `GeneMatch` wording: `kind` "The match category." becomes "Which of the record's values held the matching text, such as a previous symbol or an alias.", and `text` "The source text that matched the input." becomes "The record's value that matched the input, such as a symbol, alias or band, as the source writes it." (PM, question 1767). The jobs also passed lint (with and without the fetch crate), the ratchets, the adapter, query and type tests, the docs check, the docs text check and `make site-build`.
