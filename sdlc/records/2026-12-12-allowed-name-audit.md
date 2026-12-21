# Fields that pass the content-type ratchet only by name

Read-only audit, 2026-12-12, of core `origin/main` at `fbbe536e2`. BioData read at the pinned commit `4498978` (in `repos/biodata-public`). Nothing in the repo was edited, built or run. To get an exact list rather than a hand search, I copied the ratchet's own `content_types.rs`, `content_types/scan.rs` and tokenizer into the scratch folder, added one report function, and compiled that std-only copy with `rustc` against a `git archive` of origin/main. It reports the ratchet as passing (no unexcused field), so the list below is the ratchet's own view. Paths: `T/` is `crates/biomcp-types/src/`, `A/` is `crates/biomcp-adapters/src/`.

## PM decisions (2026-12-12)

- **The three unsure fields are BioMCP's own.** `AdverseEventReceivedCount.count` is BioMCP's sum of openFDA's daily counts. `Tensor.bytes` and `Download.bytes` carry raw bytes between adapter steps and never reach a reply as content.
- **Four (b) fields join the running closing tickets:** `Unavailable.url` in 1490; `SourceRecord.url` in 1491 if an existing BioData type fits, otherwise D2; `DiagnosticProductCodeCount.count` in 1492; `EvidenceContext.text` and `NormalizationMessage.text` in 1493.
- **The other 17 go to D1, D2 and D3,** each landing after the closing ticket that owns its files. Their BioData additions form one BioData batch, so core re-pins once.
- **The ratchet is tightened** as section 5 recommends, in one last ticket after D1 to D3 and 1494. A name excuses only a number or a flag, the word list keeps only number words, and aggregate types get no name pass.

## Summary

245 fields on listed wrappers pass only because their name is a consumer word. That means removing the word from the list would make each one fail, and no request/local kind covers it.

| Class | Count |
|---|---|
| (a) BioMCP's own | 220 (168 numbers or flags, 52 strings) |
| (b) Publisher value, or a slice or copy of one | 22 (21 strings, 1 number) |
| (d) Unsure | 3 |

Of the 22 (b) fields, 2 are already in 1493 (EvidenceContext.text, NormalizationMessage.text). Two more are probably covered by running tickets but are not on their pending lists, so the developers should confirm them: DrugFdaSupplementPurpose.Unavailable.url in 1490, and DiagnosticProductCodeCount.count in 1492. One, SourceRecord.url, sits on a type that 1491 is already reshaping. That leaves 17 for three new tickets (D1 to D3), plus one ratchet ticket (R).

**Interpretation of "already a BioData type".** `biodata::Text` and `biodata::SourceText` are BioData types, but the ratchet deliberately counts them as plain (`PLAIN`, `content_types.rs:64-65`), so a field holding them is judged by its name. NormalizationMessage.text is a `biodata::SourceText`, and it is one of the two fields the reviewer found. So I kept fields whose type is only `Text`, `SourceText` or `Markdown`, and excluded only fields holding a named BioData record or value. The ratchet never name-judges those fields in the first place.

## 1. The closed word list and how the ratchet applies it

- **The list.** `CONSUMER_WORDS` (`crates/biomcp/tests/ratchets/content_types.rs:67-68`) holds 30 words: `offset total returned index count fetched acquired page next hint notice note source_query path bytes sha256 text url limit next_offset truncated complete snapshot pool cursor query input`.
- **Where it applies.** It is used only in `fields()` (`content_types.rs:441`), for every type listed in `wrappers.txt` (all scanned types are listed now). For each field, every path its type names is checked (`scan::leaves`), looking through `Option Box Vec Section Capped Mapped BTreeMap BTreeSet PhantomData`.
- **The rule for plain values.** If a path is in `PLAIN` (`bool char`, all integer and float types, `String str Text Markdown SourceText FiniteNumber`) or starts with `NonZero`, the field passes when `own(key, kind) || among(CONSUMER_WORDS, name)` (`content_types.rs:471-472`).
  - `own()` (`:192`) holds only for `request` and `local` types in their allowed places.
  - So for every other kind, the field's name alone decides. The value's type is never checked against the word: a `Box<str>` named `text`, a `Text` named `url` and a `u64` named `count` all pass the same way.
- **The rule for other values.** BioData and transport paths (`OUTSIDE`, `:70`, or a name imported from them), listed types, non-`pub` adapter rows and the wrapper's generics pass whatever the field is called.
- **What otherwise fails.** A field that is not excused fails, unless `wrappers.txt` or a pending list has `Type.field` for it (`:480`). A `wrappers.txt` field line needs a reason that does not start with `seeded` (`:316`).
- **Consequence.** A consumer-word field needs no line and no reason, so nobody judged it. These 245 fields are the only wrapper fields the ratchet has never asked about.

## 2-3. Every field that passes only by name, classified

### (b) Publisher values (22)

Each line: field, type, what it holds, and the ticket that should take it.

1. `T/response/article/evidence.rs::EvidenceContext.text` (`Box<str>`): Semantic Scholar citation context text. BioData already has `CitationContext`. **1493**, running.
2. `T/response/variant_normalize.rs::NormalizationMessage.text` (`biodata::SourceText`): normalizer message body as written. **1493**, running.
3. `T/drug/response.rs::DrugLabelText.text` (`Box<str>`): slice of an openFDA label section ("Original text slice, preserving whitespace and wording"). **D1**.
4. `T/drug/label_find.rs::DrugLabelExcerpt.text` (`Box<str>`): label wording around a find match. **D1**; 1490 owns this file, so D1 follows 1490.
5. `T/drug/dsc.rs::DrugSafetyCommunicationCard.text` (`Option<Text>`): FDA Drug Safety Communication page text ("as FDA wrote it"). **D1**.
6. `A/fda_dsc/seed.rs::SearchRow.text` (`Option<String>`): the same FDA page text on the adapter side, read by `biomcp-query/src/drug/dsc.rs:210`. **D1**.
7. `T/drug/fda.rs::DrugFdaSupplementPurpose.Unavailable.url` (`Option<Text>`): Drugs@FDA letter URL as supplied. **1490**, to confirm. The closing record says to flatten `biodata::DrugFdaDocument { id, url }` into `Unavailable`, which takes this field too, but only `document_id` is on 1490's pending list.
8. `T/response/pdf.rs::PdfText.text` (`Option<Box<str>>`): text extracted from an FDA PMA or Drugs@FDA PDF. **D2**.
9. `T/response/pdf.rs::PdfTextHit.text` (`Box<str>`): PDF text around a match. **D2**.
10. `A/pdf/embedded.rs::Embedded.text` (`String`): whole PDF text, read by `biomcp-query/src/trial/document/text.rs`. **D2**.
11. `T/response/trial_document.rs::TrialDocumentHit.text` (`Box<str>`): trial protocol or SAP PDF text around a match. **D2**; 1492 owns this file, so D2 follows 1492.
12. `T/response/diagnostic.rs::DiagnosticRegulatoryFragment.text` (`Option<Box<str>>`): fragment of the PMA approval-order statement (`fda_pma/map.rs`, `ao_statement`). **D2**.
13. `T/response/nci_detail.rs::NciTextPage.text` (`Box<str>`): fragment of an NCI CTS trial text field. **D2**.
14. `T/response/variant_oncokb.rs::OncokbVariantRecord.Text.text` (`Box<str>`): fragment of an OncoKB text field. **D2**.
15. `T/response/section.rs::SourceRecord.url` (`Option<Text>`): a record link the publisher states, namely Allele Registry's `@id` (`allele_registry/map.rs:19,44`) and CIViC's `link` (`civic/gene_map.rs:37-45`). The other 11 builders set `None`. **1491** if its developer takes it, since 1491 already reshapes `SourceRecord`; otherwise **D2**.
16. `T/response/diagnostic_counts.rs::DiagnosticProductCodeCount.count` (`u64`): openFDA's count-endpoint tally per product code. **1492**, to confirm. The record plans BioData `DeviceProductCodeCount { product_code, count }`, but only the key is on 1492's list.
17. `T/response/article/supplement.rs::CellFragment.text` (`String`): slice of a PMC OA supplement cell. **D3**; 1493 owns the supplement code, so D3 follows 1493.
18. `A/jats/parts.rs::Row.text` (`String`): fragment of a JATS body paragraph or table row. **D3**.
19. `A/pmc_oa/supplement.rs::Supplement.url` (`Text`): link to a PMC file, built from the path PMC lists and never fetched ("returned for unsupported files"). **D3**; 1493 owns this file.
20. `T/response/article/supplement.rs::SupplementContent.url` (`Option<Text>`): the same link in the reply. **D3**.
21. `T/response/gene_discovery.rs::Match.text` (`Text`): copy of the HGNC value that matched, such as a symbol, alias or band (`hgnc/mod.rs:137-146`). Low harm, because the same reply carries the value in BioData. **D3**.
22. `T/predictor.rs::VariantComponent.note` (`Option<Text>`): MyVariant's metadata note on a component snapshot (`myvariant/metadata.rs:48`), which is a publisher caveat. 1490 is moving FDA's quarterly caveat into BioData for the same reason. **D3**.

### (d) Unsure (3)

- `T/adverse_event/response/counts.rs::AdverseEventReceivedCount.count` (`u64`, aggregate). BioMCP sums openFDA's daily receipt counts into a year or month.
  - **Deciding question:** is a sum that BioMCP computes from publisher-stated counts BioMCP's own, or a publisher statistic that belongs in BioData, as family A ruled for `FaersReactionCount`?
  - I recommend (a): BioMCP chooses the period and does the sum. If so, it gets a `wrappers.txt` line under R.
- `A/alphagenome/tensor.rs::Tensor.bytes` (`Vec<u8>`, private field of a `pub` type). AlphaGenome's decoded prediction tensor, which becomes scores later.
  - **Deciding question:** are payload bytes passed between adapter steps transport, which is exempt like `biomcp_fetch` bodies, or content?
  - I recommend transport: make `Tensor` `pub(crate)` if nothing outside the crate names it, or hold a `biomcp_decode` or `biomcp_fetch` type.
- `A/pmc_oa/supplement.rs::Download.bytes` (`Vec<u8>`). Raw supplement bytes, kept only to hash and save; the parsed sheets become BioData in 1493. Same question and recommendation as `Tensor.bytes`.

### (a) BioMCP's own (220)

How the main groups were judged:

- **Totals and counts (91).** These describe the result set (paging): BioMCP's count, or the hit total a source reports for the query. The plan defines paging as what a wrapper adds. None of them states a fact about a biomedical thing.
  - The only counts that are tallies of the world are on `aggregate` wrappers: the (b) and (d) lines above, plus `DrugLevelCount.count` (BioMCP counts DDInter rows) and `ReceiptWindow.count` (a candidate total).
- **Retrieval times, positions and paging tokens.** `fetched`, `acquired`, `offset`, `index`, `returned`, `next`, `cursor`, `limit`, `truncated` and `complete`.
- **Local identities and save receipts.** `snapshot` (BioMCP's local snapshot identity), and `path`, `bytes` and `sha256` (save and import receipts).
- **Request echoes.** `input`, `query` and `source_query` (the query BioMCP sent).
- **Hints, notes and notices.** All are constants or sentences BioMCP writes.
  - I checked every producer: `fda_dsc/read.rs:56`, `who_eml/read.rs:37`, `ddinter/bundle.rs:209`, `openfda_label/section.rs:381,414`, `grant.rs:57`, `phenotype/matches.rs:80`, `cell_line/response.rs:48`, `regulatory_context.rs:9`, `orphadata/bundle.rs:14-21` and `recurrence.rs:35`.
  - The Orphadata notice is BioMCP's own sentence that Orphadata's terms require ("BioMCP uses Orphanet/Orphadata data ..."). It is not text read from a reply.
  - The eEML hint is BioMCP's attribution of WHO's licence.
- **URLs, by one rule.** A URL is (a) when BioMCP built it from a template or declaration, or when it is the address BioMCP actually fetched (provenance). It is (b) when it is a link the record states and BioMCP passes on without fetching.
  - (a) by that rule: FAERS `Detail.url`, PMC `Document.url`, `CellLineCard.url`, `ComponentTerms.url`, `WithheldArticleText.url`, `ArticleSaved.url`, `TextContent.url`, `DiagnosticPmaHeader.url`, `GtrHeader.url`, `ErrorDetail.url`, `PdfText.url` and `RecurrenceTerms.url`.
- **One `text` field is (a).** `A/openfda_label/search/expanded.rs::NameGroup.text` is a search selector BioMCP builds.

Every (a) field, grouped by reason:

- **result-set size (paging)** (80): `A/clinvar/search.rs::SearchPage.total` (u64); `A/cpic/read.rs::Page.total` (u64); `A/ctgov/mod.rs::SearchPage.total` (Option<u64>); `A/device_search.rs::Page.total` (u64); `A/drugsfda/mod.rs::Page.total` (u64); `A/faers/search.rs::Page.total` (u64); `A/faers/suspect.rs::CandidateCap.total` (u64); `A/fda_cdx/search.rs::Search.total` (u64); `A/fda_device_recall/mod.rs::Page.total` (u64); `A/fda_drug_recall/mod.rs::Page.total` (u64); `A/gtr/search.rs::Search.total` (u64); `A/gwas/mod.rs::Page.total` (u64); `A/gwas/studies.rs::Studies.total` (u64); `A/hpo/release.rs::Matches.total` (u64); `A/interpro/mod.rs::Page.total` (u64); `A/monarch/mod.rs::Page.total` (u64); `A/monarch/phenotype/mod.rs::Page.total` (u64); `A/mychem/chembl_names.rs::ChemblNames.total` (u64); `A/mychem/mod.rs::NamePage.total` (u64); `A/mychem/name_hits.rs::NameHits.total` (u64); `A/myvariant/search.rs::SearchPage.total` (u64); `A/native_positions.rs::NativePositions.total` (u32); `A/native_window.rs::NativeWindow.total` (Option<u64>); `A/nci/mod.rs::Page.total` (u64); `A/ols/ancestors.rs::Ancestors.total` (u64); `A/ols/descendants.rs::Descendants.total` (u64); `A/ols/search.rs::SearchPage.total` (u64); `A/reactome/discovery.rs::Page.total` (u64); `A/semantic_scholar/author/papers.rs::PapersPage.total` (Option<u64>); `A/semantic_scholar/search.rs::Search.total` (u64); `A/uniprot/search.rs::SearchPage.total` (u64); `A/who_ivd/search.rs::Search.total` (u64); `T/adverse_event/response.rs::AdverseEventIdentifierRecords.total` (u64); `T/adverse_event/response.rs::AdverseEventRecords.total` (u64); `T/cell_line/page.rs::CappedPage.total` (u64); `T/cell_line/response.rs::CellLineChembl.total` (u64); `T/cell_line/response.rs::CellLineNames.total` (u64); `T/cell_line/response.rs::CellLineVariants.total` (u64); `T/cell_line/response.rs::CellLineXrefs.total` (u64); `T/drug/dsc.rs::DrugSafetyCommunicationPage.total` (u64); `T/drug/fda.rs::DrugFdaPage.total` (u64); `T/drug/purple_book_product.rs::DrugPurpleBookProducts.total` (u64); `T/drug/purple_book.rs::DrugPurpleBookPage.total` (u64); `T/drug/recall.rs::DrugRecallPage.total` (u64); `T/drug/response.rs::DrugLabelText.total` (Option<u64>); `T/drug/response.rs::DrugNameResolution.total` (u64); `T/drug/response.rs::DrugPage.total` (Option<u64>); `T/drug/response.rs::DrugRecords.total` (Option<u64>); `T/drug/safety_signal.rs::DrugSafetySignalPage.total` (u64); `T/drug/who.rs::DrugWhoPage.total` (u64); `T/drug/withdrawal.rs::DrugWithdrawalPage.total` (u64); `T/pgx/response.rs::PgxPageInfo.total` (u64); `T/predictor.rs::VariantCosmic.total` (u64); `T/protein/features.rs::ProteinFeaturePage.total` (u64); `T/protein/response.rs::ProteinChembl.total` (u64); `T/protein/response.rs::ProteinComplexes.total` (u64); `T/protein/response.rs::ProteinDomains.total` (u64); `T/protein/response.rs::ProteinFunctionResult.total` (u64); `T/protein/response.rs::ProteinInteractions.total` (u64); `T/protein/response.rs::ProteinSectionPage.total` (u64); `T/response/diagnostic.rs::DiagnosticRegulatoryFragment.total` (u32); `T/response/gene/pathways.rs::Capped.total` (u64); `T/response/page.rs::PageInfo.total` (u64); `T/response_page.rs::page!.total` (u64); `T/response_page.rs::page!.total` (u64); `T/response/pathway.rs::PathwayGenes.total` (u64); `T/response/pathway.rs::PathwayPageInfo.total` (u64); `T/response/pdf.rs::PdfText.total` (u32); `T/response/trial_get.rs::TrialRecords.total` (u32); `T/response/variant_assertions.rs::VariantAssertions.total` (u64); `T/response/variant_civic.rs::CivicClaimPage.total` (u64); `T/response/variant_civic.rs::VariantCivic.total` (u64); `T/response/variant_hotspots.rs::VariantHotspots.total` (u64); `T/response/variant_oncokb.rs::OncokbVariantRecord.Text.total` (u32); `T/response/variant_oncokb.rs::VariantOncokb.total` (u64); `T/response/variant_population.rs::VariantGwas.total` (u64); `T/study/response.rs::StudyFiles.total` (u64); `T/study/response.rs::StudyMutations.total` (u64); `T/study/response.rs::StudySamples.total` (u64); `T/study/structural_variants.rs::StudyStructuralVariants.total` (u64)
- **position** (28): `A/native_window.rs::NativeWindow.offset` (u32); `A/purple_book/cber.rs::CberProduct.index` (usize); `A/semantic_scholar/author/papers.rs::PapersPage.offset` (u32); `T/adverse_event/response/rows.rs::AdverseEventDevice.index` (u32); `T/adverse_event/response/rows.rs::AdverseEventDrug.index` (u32); `T/adverse_event/response/rows.rs::AdverseEventNarrativeItem.index` (u32); `T/adverse_event/response/rows.rs::AdverseEventReaction.index` (u32); `T/adverse_event/response.rs::AdverseEventIdentifierRecords.offset` (u32); `T/adverse_event/response.rs::AdverseEventRecords.offset` (u32); `T/cell_line/response.rs::CellLineChembl.offset` (u32); `T/cell_line/response.rs::CellLineIdentityPage.offset` (u32); `T/cell_line/response.rs::CellLineNames.offset` (u32); `T/cell_line/response.rs::CellLineVariants.offset` (u32); `T/cell_line/response.rs::CellLineXrefs.offset` (u32); `T/drug/response.rs::DrugLabelText.offset` (u32); `T/drug/response.rs::DrugRecords.offset` (u32); `T/pgx/response.rs::PgxPageInfo.offset` (u32); `T/response/article/supplement.rs::CellFragment.offset` (u32); `T/response/diagnostic_companion.rs::CompanionOwned.index` (u32); `T/response/diagnostic.rs::DiagnosticRegulatoryFragment.offset` (u32); `T/response/nci_detail.rs::NciArmRecord.Intervention.index` (u32); `T/response/nci_detail.rs::NciTextPage.offset` (u32); `T/response/page.rs::PageInfo.offset` (u32); `T/response/pathway.rs::PathwayPageInfo.offset` (u32); `T/response/pdf.rs::PdfText.offset` (u32); `T/response/trial_get.rs::TrialEligibilityPage.offset` (u32); `T/response/trial_get.rs::TrialRecords.offset` (u32); `T/response/variant_oncokb.rs::OncokbVariantRecord.Text.offset` (u32)
- **retrieval time** (21): `A/adverse_event_sources/received.rs::ReceivedPage.fetched` (Option<i64>); `T/adverse_event/response.rs::AdverseEventPage.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineAssayCount.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineCard.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineChembl.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineIdentityPage.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineNames.fetched` (Option<u64>); `T/cell_line/response.rs::CellLinePage.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineVariants.fetched` (Option<u64>); `T/cell_line/response.rs::CellLineXrefs.fetched` (Option<u64>); `T/phenotype/mod.rs::associations!.fetched` (Option<u64>); `T/phenotype/mod.rs::PhenotypeMatches.fetched` (Option<u64>); `T/response/article_cards.rs::ArticleResolution.Resolved.fetched` (Option<u64>); `T/response/disease.rs::DiseaseGenes.fetched` (Option<u64>); `T/response/disease.rs::DiseaseIncidence.fetched` (Option<u64>); `T/response/disease.rs::DiseasePhenotypes.fetched` (Option<u64>); `T/response/disease.rs::DiseaseSites.fetched` (Option<u64>); `T/response/disease.rs::DiseaseSurvival.fetched` (Option<u64>); `T/response/nci_trial.rs::NciTrialItem.fetched` (Option<u64>); `T/response_page.rs::page!.fetched` (Option<u64>); `T/response/trial_get.rs::TrialCardItem.fetched` (Option<u64>)
- **acquisition time** (10): `A/cbioportal/studies/files.rs::Directory.acquired` (Option<u64>); `A/cbioportal/studies/sections.rs::Records.acquired` (Option<u64>); `T/response_page.rs::page!.acquired` (Option<u64>); `T/response/source.rs::CopyReceipt.acquired` (Option<i64>); `T/study/response.rs::StudyCopyNumber.acquired` (Option<u64>); `T/study/response.rs::StudyFiles.acquired` (Option<u64>); `T/study/response.rs::StudyMutations.acquired` (Option<u64>); `T/study/response.rs::StudySamples.acquired` (Option<u64>); `T/study/response.rs::StudySnapshot.acquired` (u64); `T/study/structural_variants.rs::StudyStructuralVariants.acquired` (Option<u64>)
- **result-set size or BioMCP tally** (9): `A/europepmc/mod.rs::Search.count` (u64); `A/faers/suspect.rs::ReceiptWindow.count` (u64); `A/litvar/mod.rs::Search.count` (Option<u64>); `A/pubmed/mod.rs::SearchIds.count` (u64); `A/pubtator/search.rs::Search.count` (u64); `T/drug/response.rs::DrugLevelCount.count` (u64); `T/response/error/envelope.rs::ErrorDetail.count` (Option<u64>); `T/response/source.rs::SourceOutcome.count` (Option<u64>); `T/response/variant.rs::VariantSearchExclusions.count` (u32)
- **BioMCP-written guidance (constants or format! in adapters/query)** (9): `A/fda_dsc/read.rs::Communications.hint` (Option<Text>); `T/drug/dsc.rs::DrugSafetyCommunicationCard.hint` (Option<Text>); `T/drug/dsc.rs::DrugSafetyCommunicationPage.hint` (Option<Text>); `T/drug/eml.rs::DrugEssentialMedicines.hint` (Option<Text>); `T/drug/response.rs::DrugInteractions.hint` (Option<Text>); `T/drug/response.rs::DrugLabel.hint` (Option<Text>); `T/drug/sections.rs::DrugInteractionsPart.hint` (Option<Text>); `T/drug/sections.rs::DrugLabelPart.hint` (Option<Text>); `T/response/grant.rs::GrantPage.hint` (Box<str>)
- **byte count or request body BioMCP computed** (6): `A/alphagenome/score.rs::ScoreRequest.bytes` (Vec<u8>); `T/response/article/pdf.rs::PdfSaved.bytes` (u64); `T/response/article_text.rs::ArticleSaved.bytes` (u64); `T/response/gene.rs::SyncResult.bytes` (u64); `T/response/pathway.rs::WikiPathwaysCatalogReceipt.bytes` (u64); `T/response/trial_document.rs::TrialDocumentSaved.bytes` (u64)
- **paging** (6): `A/native_window.rs::NativeWindow.limit` (u32); `T/pgx/response.rs::PgxPageInfo.returned` (u32); `T/response/page.rs::PageInfo.returned` (u32); `T/response/pathway.rs::PathwayPageInfo.next_offset` (Option<u32>); `T/response/pathway.rs::PathwayPageInfo.returned` (u32); `T/response/variant_civic.rs::CivicClaimPage.returned` (u32)
- **request echo** (6): `T/drug/markets.rs::Fields.input` (Text); `T/drug/response.rs::DrugNameResolution.input` (Text); `T/drug/sections.rs::DrugSectionReply.input` (Option<Text>); `T/drug/who.rs::Fields.input` (Text); `T/response/source.rs::SourceNotice.DrugNameSearch.input` (crate::Text); `T/response/source.rs::SourceNotice.VariantSearch.input` (crate::Text)
- **paging token** (5): `A/ctgov/mod.rs::SearchPage.next` (Option<Text>); `A/interpro/mod.rs::Page.cursor` (Option<Text>); `A/semantic_scholar/author/papers.rs::PapersPage.next` (Option<u32>); `A/semantic_scholar/graph.rs::Edges.next` (Option<u32>); `A/uniprot/search.rs::SearchPage.cursor` (Option<Text>)
- **hash BioMCP computed** (5): `T/response/article/pdf.rs::PdfSaved.sha256` (Text); `T/response/article/supplement.rs::SupplementContent.sha256` (Option<Text>); `T/response/article_text.rs::ArticleSaved.sha256` (Text); `T/response/pathway.rs::WikiPathwaysCatalogReceipt.sha256` (Text); `T/response/trial_document.rs::TrialDocumentSaved.sha256` (Text)
- **BioMCP's local snapshot identity** (4): `T/adverse_event/response.rs::AdverseEventFaersCard.snapshot` (Option<Text>); `T/adverse_event/response.rs::AdverseEventMaudeCard.snapshot` (Option<Text>); `T/adverse_event/response.rs::section!.snapshot` (Option<Text>); `T/response/diagnostic.rs::DiagnosticCompanion.snapshot` (Option<Box<str>>)
- **exact query BioMCP sent** (3): `T/adverse_event/response.rs::AdverseEventPage.source_query` (Box<str>); `T/response/diagnostic.rs::DiagnosticPage.source_query` (Option<Box<str>>); `T/response/variant.rs::VariantPage.source_query` (String)
- **paging flag** (3): `T/drug/label_find.rs::DrugLabelMatches.truncated` (bool); `T/drug/response.rs::DrugRecords.truncated` (Option<bool>); `T/response/page.rs::PageInfo.truncated` (Option<bool>)
- **BioMCP-written statement constant (Orphadata's requested acknowledgment is BioMCP's own sentence; recurrence notice is its terms label)** (3): `T/drug/response.rs::DrugRegulatoryContext.notice` (Box<str>); `T/response/disease.rs::OrphanetEpidemiologyItem.notice` (Box<str>); `T/response/recurrence.rs::RecurrenceTerms.notice` (Box<str>)
- **local save path** (3): `T/response/article/pdf.rs::PdfSaved.path` (Text); `T/response/article_text.rs::ArticleSaved.path` (Text); `T/response/trial_document.rs::TrialDocumentSaved.path` (Text)
- **scan state** (2): `A/alphagenome/score_envelope.rs::ScoreEnvelope.complete` (usize); `T/response/article/evidence.rs::CitationContexts.complete` (bool)
- **BioMCP-written caveat constant** (2): `T/cell_line/response.rs::CellLineVariationMatch.note` (Box<str>); `T/phenotype/mod.rs::PhenotypeMatches.note` (Option<Box<str>>)
- **address BioMCP fetched** (2): `T/response/article_text.rs::ArticleSaved.url` (Text); `T/response/article_text.rs::TextContent.url` (Option<Text>)
- **request URL BioMCP used** (1): `A/faers/detail.rs::Detail.url` (biodata::Text)
- **selector BioMCP builds** (1): `A/openfda_label/search/expanded.rs::NameGroup.text` (String)
- **address BioMCP fetched the JATS from** (1): `A/pmc_oa/mod.rs::Document.url` (biodata::Text)
- **query BioMCP sends** (1): `A/variantvalidator/fit.rs::FitQuery.query` (String)
- **built from a template and the accession** (1): `T/cell_line/response.rs::CellLineCard.url` (Option<Text>)
- **BioMCP's own terms declaration (components.rs)** (1): `T/predictor.rs::ComponentTerms.url` (Text)
- **built from a template and the article ID** (1): `T/response/article.rs::WithheldArticleText.url` (Option<crate::Text>)
- **built from a template and the PMA number** (1): `T/response/diagnostic.rs::DiagnosticPmaHeader.url` (Text)
- **built from a template and the GTR accession** (1): `T/response/diagnostic.rs::GtrHeader.url` (Text)
- **error envelope** (1): `T/response/error/envelope.rs::ErrorDetail.url` (Option<crate::Text>)
- **address of the PDF BioMCP read (provenance)** (1): `T/response/pdf.rs::PdfText.url` (biodata::Text)
- **BioMCP's cBioPortal terms declaration** (1): `T/response/recurrence.rs::RecurrenceTerms.url` (Box<str>)
- **PDF page number BioMCP found** (1): `T/response/trial_document.rs::TrialDocumentHit.page` (u32)

## 4. Tickets for the (b) fields

Four of the 22 belong to running tickets. Tell each developer now, so the fields are not missed:

- **1493**: EvidenceContext.text and NormalizationMessage.text, already in its scope.
- **1490**: confirm that `DrugFdaSupplementPurpose.Unavailable.url` moves into `DrugFdaDocument` with `document_id`. No BioData addition is needed, because `DrugFdaDocument` already has `url`.
- **1492**: confirm that `DiagnosticProductCodeCount.count` moves with its key into the planned `DeviceProductCodeCount { product_code, count }`.
- **1491**: offer `SourceRecord.url`, since 1491 already flattens `Identifier<Text>` into `SourceRecord`. If it is declined, it goes to D2.

Three new tickets cover the other 17, plus R. Each is core plus BioData, uses the 14xx format and the closing record's common Keeps (reply JSON unchanged) and common Proof, and lands after the running ticket that owns its files:

- **D1 (core + BioData). Drug label and FDA communication text hold BioData values.** Size S.
  - **Fields:** `DrugLabelText.text`, `DrugLabelExcerpt.text`, `DrugSafetyCommunicationCard.text` and `fda_dsc::SearchRow.text`.
  - **BioData additions:** a named label-wording value in `drug::label` (used for both the slice and the excerpt), and a communication page-text value in `drug::regulatory::notices`. Both are transparent text newtypes like `CitationContext`, and both only add.
  - **Touches:** `T/drug/{response.rs,label_find.rs,dsc.rs}`, `A/fda_dsc/{seed.rs,read.rs}`, `biomcp-query/src/drug/{dsc.rs,openfda_label/}`.
  - **Order:** after 1490, which owns `label_find.rs` and the label-find builder.
- **D2 (core + BioData). Document and record text fragments hold BioData values.** Size M (BioData half S).
  - **Fields:** `PdfText.text`, `PdfTextHit.text`, `pdf::Embedded.text`, `TrialDocumentHit.text`, `DiagnosticRegulatoryFragment.text`, `NciTextPage.text`, `OncokbVariantRecord.Text.text`, and `SourceRecord.url` if 1491 declines it.
  - **BioData additions:**
    - A document-text value for text read from a PDF, shared by FDA PMA, Drugs@FDA and trial documents.
    - Named fragment values for the PMA approval-order statement (`diagnostic::regulatory`), an NCI trial text field and an OncoKB text field.
    - If `SourceRecord.url` comes here, an optional `url` on `Identifier` or a small record-link value.
    - All of these only add.
  - **Touches:** `T/response/{pdf.rs,trial_document.rs,diagnostic.rs,nci_detail.rs,variant_oncokb.rs}`, `A/pdf/`, `A/fda_pma/map.rs`, and `biomcp-query/src/{trial/document/,diagnostic/summary.rs,drug/drugsfda/history_read.rs}` along with the NCI and OncoKB builders.
  - **Order:** after 1492 (`trial_document.rs`) and, for `SourceRecord`, after 1491.
- **D3 (core + BioData). Article fragments, supplement links, gene matches and component notes hold BioData values.** Size S.
  - **Fields:** `CellFragment.text`, `jats::parts::Row.text`, `pmc_oa::Supplement.url`, `SupplementContent.url`, `gene_discovery::Match.text` and `VariantComponent.note`.
  - **BioData additions:**
    - `SupplementFile` gains an optional `url`.
    - A supplement cell-text value.
    - `gene::GeneMatch { kind, text }`, beside the existing `MatchKind`.
    - A MyVariant component-caveat value, following 1490's FDA caveat record.
    - All of these only add.
  - **Alternative for `jats::parts::Row`:** make it non-`pub` if no other crate reads it; it then becomes an exempt wire row.
  - **Order:** after 1493, which owns `pmc_oa/supplement.rs` and the supplement page and fragment code.
  - **Left by 1499:** `gene_discovery::Match` stays as a wrapper holding only `biodata::GeneMatch` under `serde(flatten)`, to keep the published `biomcp.gene-match/2` contract; remove it at that contract's next major version.
- **R (core). Names never excuse text.** This is the ratchet change in section 5. It lands last, after D1 to D3 and after 1494, because 1494 rewrites the same file. Size S: one code change plus about 55 `wrappers.txt` lines with reasons.

**BioData additions are needed by D1, D2 and D3.** No addition is needed for the 1490 and 1492 confirmations, nor for 1491 if it takes `SourceRecord.url` as a plain field beside the identifier. As in the closing record, the three BioData halves can ship as one BioData batch, so core re-pins once.

## 5. Should the ratchet be tightened?

Yes. The hole is structural: the name decides and the type is never checked, so any field called `text`, `url` or `note` can hold publisher wording forever without anyone writing a reason. 21 of the 22 (b) fields are strings that pass this way. The one number among them, a `count` on an `aggregate` wrapper, is exactly the kind of tally family A moved to BioData.

**Recommended change** (in `fields()`, `content_types.rs:471-472`, and the constants above it):

1. **Only numbers and flags pass by name.** For a plain path, `among(CONSUMER_WORDS, name)` counts only when the path is `bool`, an integer type or `NonZero*`. A `String`, `str`, `char`, `Text`, `SourceText` or `Markdown` path passes only through `own()` (the request and local kinds) or a `Type.field | REASON` line in `wrappers.txt`.
2. **Trim the word list to number words:** `offset total returned index count fetched acquired page next bytes limit next_offset truncated complete pool`. Delete the text words: `text url hint notice note snapshot path sha256 source_query query input cursor`.
3. **No name pass on an `aggregate` wrapper.** Its key and its count are where publisher tallies hide, so every plain field there needs a line or a BioData type.
4. Optionally, do not let `Vec<u8>` pass by the word `bytes`, which closes the `Tensor` and `Download` case.

Why not "require BioData or a BioMCP-computed type"? Removing `Text` and `SourceText` from `PLAIN` would make things worse: a `biodata::Text` path would then pass as BioData whatever its name. Requiring BioMCP newtypes for every hint, path and URL would add roughly 50 one-off types for no gain. A line with a reason gives the same judgment at the cost of one line each.

**Effect, simulated on today's tree:** 78 fields that pass today would fail.

- All 22 (b) fields, which D1 to D3 and the running tickets fix.
- 1 (d) field, `AdverseEventReceivedCount.count`.
- 55 (a) fields that need a `wrappers.txt` line with a reason.
  - 52 are strings: hints, notes, notices, request echoes, URLs BioMCP built or fetched, snapshot identities, paths, hashes and paging tokens.
  - 3 are on aggregate wrappers: `ReceiptWindow.count`, `DrugLevelCount.count` and `CellLineAssayCount.fetched`.
- The 168 numeric (a) fields keep passing with no edit.

**Risk of false failures.** These are low and bounded:

- None of the 55 is a false alarm in the sense of a wrong verdict: each is a string field whose ownership nobody had stated. The cost is writing one reason line each, once.
- Going forward, every new BioMCP-written string field (a hint, a path, a URL) needs a line. The failure message already says what to write. That friction is the point.
- Merge risk is with the running tickets' `wrappers.txt` edits. The list is sorted with one item per line, so the lines merge, and R lands last anyway.
- One residual gap remains by design: a numeric publisher value that sits on a non-aggregate wrapper under a paging word, such as a source's reported total, still passes. That matches the plan's definition of paging.
- One judged case (PM, 2026-12-12, under 1500): `ErrorDetail.url` passes with a reason line although, for a refused PDF save, it repeats the open-access link Semantic Scholar states in BioData's `AuthorPaperAccess`. The PM ruled it BioMCP's own refusal content, a locator of the target BioMCP refused, not a fact about the paper; a BioData link type can follow if the 1.0 adversarial review disagrees.

## Other things worth knowing

- origin/main is still before C1 (1489): `PENDING` is `m_drug_regulatory 10`, `z_closing 153` (`content_types.rs:57,59`).
- `VariantComponent.version` and `.license` sit in `wrappers.txt` as snapshot identity and source terms. 1491's ruling is that a publisher's stated release version is a BioData value, so `version` arguably belongs to the same family as the `.note` field in D3. That is outside this audit's question; the PM should judge it when D3 is filed.
