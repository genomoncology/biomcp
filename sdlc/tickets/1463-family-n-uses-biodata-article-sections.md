# 1463 — Family N uses BioData: article sections

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (article sections) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family N of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Indexing, TLDR, citation counts, PubTator annotations, figure captions, supplement files, LitVar candidates, LitSense sentences, PDF links, three vocabularies; `ArticleKey` becomes `ArticleIdentity`; `ArticleItem` holds `ArticleCitation`. BioData half (S). Core half (M): `article/indexing.rs`, `response/article.rs`, `article_sections.rs`, `article_text.rs` (`FigureCaption` only), `response/article/pdf.rs`, `supplement.rs`; adapters `pubmed`, `semantic_scholar` (2 carriers), `icite`, `pubtator`, `litvar` (1 carrier), `litsense`, `europepmc`, `pmc_oa`. JSON: unchanged. This completes the article half of 1396. Collides with: nothing.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family N paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0046

## PM decision: the row key becomes BioData's `ArticleIdentity`

The Scope says "JSON: unchanged", but `ArticleKey` serialized as `{"namespace": ..., "id": ...}` and BioData's `ArticleIdentity` serializes each identifier under its own field (`{"pmid": "..."}`). The developer asked whether to keep a core key or use `ArticleIdentity`. The PM answered (2026-12-10): use `ArticleIdentity`; the `/2` bumps of BioData's `article-identity` and `article`, the reply schema bumps and the pool store version bump are right, on two conditions:

1. Every string an agent passes back stays identical: MCP search and fetch result IDs, next-step commands, and any `get article` argument built from the key. A case checks a Semantic Scholar-only paper and a PMID paper through the research tools.
2. Help, docs pages and saved replies that show the key change in this ticket.

## Report

Moved to BioData (15 types, the local declarations deleted): `Indexing` (`ArticleIndexing`), `Tldr` (`ArticleTldr`), `Citations` (`ArticleCitationCounts`), `AnnotatedEntity`, `AnnotationKind`, `FigureCaption`, `SupplementFile` (with `FileKind`, now `SupplementFileKind`), `LitVarCandidate`, `ArticleSentence`, `OpenAccessStatus` (now the text `status` of BioData's `AuthorPaperAccess`), `CitationIntent`, `ArticleKey` (`ArticleIdentity`), and the Semantic Scholar adapter's `PdfLink` (`AuthorPaperAccess`, the paper access record author paper details already use), `ExternalIds` (`ArticleIdentity`) and `Author` (`AuthorByline`). The JATS `Supplement` row is gone too: the reader builds `SupplementFile` directly. PMC's processing version and manuscript flag are BioData's `PmcRecordVersion`, flattened so their JSON is unchanged.

Kept as wrappers, each with a kind and a reason in `wrappers.txt`:

- `ArticleItem` (section-holder): the plan's "`ArticleCitation` plus search fields". It holds BioData's `ArticleCitation`, `ArticleIdentity`, `ArticleSentence` and `CitationIntent`; its own fields are what BioMCP joins or computes (rank per source, citation count for ordering, open-access and influential search fields, checked flags, capped contexts).
- `PdfLink` (section-holder): BioData's `AuthorPaperAccess`, flattened (`url`, `status`, `license`, `disclaimer` as Semantic Scholar writes them), plus BioMCP's reading of the label, `recognized_license`, and its plain-words `license_terms`. Review (2026-12-10) ruled out a second BioData record for the same `openAccessPdf` object.
- LitVar's `Variant` (name-resolution): the record BioMCP selected for a typed variant between autocomplete and the publication lookup.

`ArticleSections.indexing` holds `ArticleIndexing<Capped<Text>>`: BioMCP caps affiliations at ten with the total, so the record is generic over its affiliation list. The ratchet reads the `Text` argument as a plain field, so the field has an exception with that reason; `jats::Body.identifiers` (`Identifier<Text>`) has the same.

Conversion functions, each run on a recorded reply in `crates/biodata-convert-example/tests/saved_replies.rs` and from the example program: `pubmed::to_indexing`, `icite::to_citation_counts`, `semantic_scholar::to_tldr`, `semantic_scholar::to_pdf_link`, `pubtator::to_annotations`, `litvar::to_candidates`, `litsense::to_sentences`, `pmc_oa::to_figure_captions` and `pmc_oa::to_supplement_files`. The family modules now build without the `fetch` feature; their network parts sit in `fetch!`. Europe PMC has no family-N record: its search rows become `ArticleItem`s, whose content is the BioData `ArticleCitation` it already used.

Unknown values: the PDF link's access category and license label stay as Semantic Scholar writes them (`GREEN`, `CCBY`), so a new one keeps the link and is never read as another value; an unrecognized or missing license has no `recognized_license`, and its `license_terms` still say, as on main, that no Creative Commons license was recognized and free to read is not free to reuse (review, 2026-12-11) (case `article/pdf/unlisted-status`, status `DIAMOND` and label `SYNTHETIC-NEW-LICENSE`). An unknown citation intent is dropped with a problem and the edge kept, as before; PubTator kinds outside the six listed are a scope filter, as before.

The row key change: `ArticleItem.key` is BioData's `ArticleIdentity` (`{"pmid": "..."}` where it was `{"namespace": "pubmed", "id": "..."}`), so `article-page` moves to `/12`, `article-edges` to `/13` and `article-recommendations` to `/12`. The section records change shape too (the PDF link is the paper access record, so its status and license are text and `recognized_license` is new, a figure label is optional, the PMC version fields are BioData's), so `article-cards` moves to `/11`, `article-pdf` to `/8` and `article-text` to `/9`; the schema release check refused `article-pdf` at its old ID, and the other two hold the same changed records. The research tools map the key to the same IDs, namespaces and links as before (`crates/biomcp/src/mcp/research/records.rs`); cases `mcp/research-article-keys` and `mcp/research-article-fetch` check a DOI row and PMID rows through research search and fetch, `mcp/research-article-semantic-only` checks a Semantic Scholar-only row through the biomcp tool, and `mcp/research-article-semantic-search` (authored replay `article/search/synthetic-semantic-only`) shows research search giving a Semantic Scholar-only row no result, as before, while the row stays in the envelope keyed by its Semantic Scholar ID. (A unit test in `src/` was refused by the placement ratchet, whose list of inline-test locations this ticket does not extend.) Saved search pools are keyed by the key's JSON, so the store version moves to 7 and an older store's pools are cleared on open. The two site examples that read the key take its one value.

The conversion functions live in each source module; PMC's two are in `jats/saved.rs` and re-exported from `pmc_oa`, because a new submodule of `pmc_oa` would add a parent module with logic. Silent drops the adapter-value audit flagged are now problems: a PDF URL that is not valid text, and a Semantic Scholar identity that fails to check.

Pin: BioData branch `pin/0046-family-n-on-dc43ff8`, commit `4ae41cab8771a7ae53ba36aebf4c6a406f952719`: core main's pin (`dc43ff8`) plus only family N's changes from biodata-public/0046 (tip `85b3ced`), without families F and G, whose core halves have not landed. The lander re-pins onto the wave's BioData commit.

Checks after the review fixes: job m5:548 on `7a118c8` passed format, schema generation, site reference pages, lint, the conversion tests, 1,898 cases, docs and site build; the ratchets failed only on a `src/` unit test's placement, which the case `mcp/research-article-semantic-search` replaces. Earlier, m5:502 failed to compile (`Option<Text>` has no `as_deref`) and the schema check compared the changed PDF link against this branch's unreleased `/8`, so `article-pdf` and `article-cards` were regenerated from main's checked-in baseline.

## Field exceptions in `wrappers.txt`

After the moves, 69 field lines of family N's wrappers need a judgment: the unjudged ones from the old pending list, the fields of the three types now kept as wrappers, and two new ones (`jats::Body.identifiers`, `ArticleSections.indexing`). PM ruling (2026-12-10): split them. Review (2026-12-10) moved `Part.context` and `SheetRow.sheet` from the computed list to pending.

BioMCP computes or adds these 35, which stay in `wrappers.txt` with their reasons (paging, status, positions, counts, rendering and the caller's request):

- litsense `Search.capped`, pubtator `Search.short`, Semantic Scholar `Search.received`, `PapersPage.received`, `Recommendations.received`: paging state of BioMCP's own requests.
- pubtator `Term.0`, litvar `Search.term`, `Variant.term`: the query term BioMCP built or resolved from the caller's words.
- pmc_oa `Document.license_stated`, pubmed `FetchedArticles.unbound_book`, Semantic Scholar `Edge.contexts_refused`, `ArticleItem.license_not_checked`, `ArticleItem.open_access_not_checked`, `SupplementContent.search_message`: whether BioMCP recognized, refused, skipped or found something.
- `ArticleItem.found_by`: each source that returned the row and its rank, BioMCP's merge index.
- `PdfLink.license_terms`, `Supplements.license_terms`, `FullText.license_terms`: BioMCP's plain-words reading of the license. (`PdfLink.recognized_license` holds BioData's `License`, so the ratchet needs no line for it.)
- JATS `BodyRow.context`, `Part.continuation`, `Part.separator`, `Row.source_row`, `TextPart.number`, `TextPart.tokens`, `TextContent.part`, `TextContent.scope`, `TextHit.part`, `ArticleSaved.parts`: how BioMCP splits, sizes, numbers and saves the body it read.
- `TextContent.forms`, `SupplementContent.forms`: the other forms BioMCP can show.
- Sheets: `CellFragment.column`, `CellFragment.first_row`, `FirstSheetRow.row`, `SheetRow.row`, `SheetInfo.rows`: positions and counts BioMCP reads off the file.

These 34 hold a value a publisher states. They are back on `pending/n_article.txt` with `max: 34` (PENDING 34), counted as debt; the follow-up pair gives them BioData homes and takes the list to 0:

- Flags and counts joined onto rows: Europe PMC `Access.open_access`, `ArticleItem.open_access`, Semantic Scholar `Edge.is_influential`, `ArticleItem.influential`, `ArticleItem.cited_by`, `PaperSummary.citation_count`, `PaperSummary.influential_citation_count`, `PaperSummary.error`.
- Semantic Scholar decode-row values mapped into BioData `ArticleCitation`: `Paper.venue`, `Paper.year`.
- Citing sentences: `Edge.contexts`, `ArticleItem.contexts`.
- LitVar record IDs: `Candidate.id`, `Variant.id`.
- Article body text and its labels: JATS `Body.title`, `Body.identifiers`, `BodyRow.markdown`, `BodyRow.plain`, `BodyRow.references`, `Part.heading_path`, `Paragraph.markdown`, `Paragraph.references`, `Reference.id`, `TextContent.markdown`, `TextContent.heading_path`, `TextHit.markdown`, `TextHit.heading_path`, `TextPart.title`.
- Supplement sheet content: `SheetInfo.name`, `SheetRow.cells`, `SheetRow.sheet`, `FirstSheetRow.cells`.
- `Part.context`: the publisher's text BioMCP repeats as context for the next part.
- `ArticleSections.indexing`: BioData's `ArticleIndexing` itself; the ratchet flags only its generic `Capped<Text>` affiliation list.