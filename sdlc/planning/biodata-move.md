# Finishing the move of BioMCP's content types into BioData: inventory, guard and tickets

Read-only planning study, 2026-12-09. Nothing was built or run. Core: the core repository at `5be130bd5` (origin/main; the code is the release candidate `229d86bac`, the two later commits are planning records and `sdlc/relay.json`). BioData: `genomoncology/biodata` `origin/main` at `59d5331f`, read with `git show` from a local checkout. `git ls-remote` on 2026-12-09 shows BioData `main` is still `59d5331f`, so core's pin is the tip; nothing has moved past it. Paths are relative to the core checkout unless they say BioData.

The machine-readable classification behind section 1 is `biodata-move-classification.json` (each content type with its family and mark, and every other type grouped by wrapper kind). The scripts that produced it are in `bd/`.

## Verdict

BLOCKS 1.0, as Ian states the bar. 222 content types are still declared in `crates/biomcp-types`, plus 15 content-carrying structs in `crates/biomcp-adapters`. The move is finishable: 174 need a BioData type and 48 already have one that core copies. It is 34 tickets in three landing waves, about four working days with seven parallel developers, or about two and a half days if every type moves with its present field names and the renames wait.

Who does it: BioData has no team of its own. BioMCP's PM owns BioData's plan and coordination (BioData `sdlc/decisions/2026-11-11-consumers-build-changes-and-pin-commits.md`, Jarvis confirming for Ian). The consumer that needs a change builds it in BioData under `make gate` and a fresh reviewer; a change that only adds lands with a notice; a change to existing behaviour or layout is ordered by BioData's PM first; `crates/biodata/tests/hgvs_layout.rs` is never relaxed without the second consumer's owner. BioData still runs on `pm` (`sdlc/pm.json`, no `relay.json` on its main); core now has `sdlc/relay.json`. BioData idea 0016 ("Move the 80 content types and 16 vocabularies") is still open with the trigger "When Ian restarts BioData work", which happened on December 3.

## Corrections to the audit (`core-architecture.md`)

Its findings 1 to 4 hold. Details I could confirm or had to correct:

- **Confirmed.** Pin `59d5331f` in `Cargo.toml:41`, `Cargo.lock` and `deny.toml:118`. 83 checked-in schemas carry `biodata.*` IDs; I compared them with BioData's `schemas/`: 43 are identical, 40 differ, none is missing from BioData. `release/schema-baseline.json` is 298 schemas at `454fa3e26`, status "release-candidate". Seven `_label` fields remain in `crates/biomcp-types/src/adverse_event/` (`serious_label`, `sex_label`, `age_unit_label`, `qualification_label`, `role_label`, `action_taken_label`, `outcome_label`). The NCI structs with NCI field names remain.
- **Count of types.** The audit counted 617 (its grep) public types in `biomcp-types`. There are 627 `struct`/`enum` items, and another 140 enums declared through `biodata::wire_enum!`, `native_enum!` and `canonical_enum!` that a grep for `pub enum` cannot see. Total 767. Thirty of the macro enums are publisher vocabularies (CIViC, AlphaGenome, ClinVar record kinds and so on), which are content.
- **Count of content.** The audit said "over 150". Named one by one it is 222 in `biomcp-types`, plus 15 in the adapters.
- **Author family.** The audit lists `AuthorPublication` and `AuthorLiterature` as local content. Both only hold BioData's `ArticleHeader` and a cap, so they are wrappers. Author needs no work.
- **ClinVar gene counts.** `ClinVarGeneCounts` and its two parts are totals BioMCP computes from its own searches, so I file them as wrappers (aggregate). The PM may rule otherwise (decision 8).
- **Schema IDs already follow ownership.** `crates/biomcp-types/tests/schemas/ownership.rs` fails when a `biodata::` type has a `biomcp.` ID or the reverse. So every type that moves changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1` without anyone choosing to.
- **How the four moved families kept their JSON.** `DiseaseCard`, `Article`, `NciTrial` and `TrialPostedCard` hold the BioData record under `#[serde(flatten)]`. That is the pattern for every ticket below: the wrapper keeps paging and status fields and flattens the BioData record, so the reply's field names do not change unless a ticket says so.

## 1. The verified inventory

### The rule that separates content from wrapper

It is BioData's own ruling (BioData `sdlc/decisions/2026-11-01-biodata-holds-pure-content.md`), made checkable:

- **Content** is a type that states something a publisher says about a biomedical thing: an entity, an identifier, a coordinate, a notation, a vocabulary term, or a publisher's record. In code: a struct in `biomcp-types` or a `pub` struct in `biomcp-adapters` that has at least one field holding a plain value (text, number, boolean, date, or a local enum) whose name is not a consumer concern; or an enum whose spellings are a publisher's.
- **Wrapper** is a type whose every field is (a) a BioData type, (b) another wrapper, or (c) a plain value whose name is a consumer concern: a request or its echo, an envelope, a reply or fetch status, a problem, a next step, a page, offset, total, cap or index, a continuation, a search aggregate BioMCP computed, a match class BioMCP assigned, a text window over a document BioMCP read, a snapshot or fetch time, a source or key identity, a local file path, or a name-resolution trace.
- A type that mixes the two is content until it is split: the content part moves, and the wrapper holds it and does not copy its fields.

Publisher status (a recall status, a trial status) is content. Reply status is not.

### Marks

- **(M)** needs a BioData type: new, or an existing one extended.
- **(R)** BioData already has the type; core uses it and deletes its copy. This includes the ten "wrap, not move" types of the November 1 list, which copy fields they should hold.
- **(W)** stays in core.

### Counts

| Family | M | R | Content total | Main files under `crates/biomcp-types/src/` |
|---|---|---|---|---|
| Adverse events (FAERS, MAUDE, VAERS) | 4 | 10 | 14 | `adverse_event/response.rs`, `adverse_event/response/rows.rs`, `adverse_event/vaers.rs` |
| Diagnostics (GTR, PMA, 510(k), device recalls, companion) | 5 | 11 | 16 | `response/diagnostic.rs`, `device_recall.rs`, `diagnostic_companion.rs`, `gtr_relations.rs` |
| GWAS | 11 | 0 | 11 | `gwas/response.rs`, `response/variant_population.rs` |
| Gene sections | 21 | 1 | 22 | `response/gene/*.rs`, `response/gene_discovery.rs` |
| Variant | 43 | 6 | 49 | `response/variant_assertions.rs`, `variant_civic.rs`, `civic_vocabulary.rs`, `variant_oncokb.rs`, `variant_hotspots.rs`, `variant_population.rs`, `alphagenome*.rs`, `variant.rs`, `recurrence.rs`, `predictor.rs` |
| Disease | 5 | 1 | 6 | `response/disease.rs`, `disease_hpo.rs`, `disease_validity.rs` |
| Drug | 24 | 5 | 29 | `drug/*.rs` |
| Trial (ClinicalTrials.gov) | 23 | 2 | 25 | `response/trial_results.rs`, `trial_flow.rs`, `trial_get.rs`, `trial_header.rs` |
| Trial (NCI) | 8 | 3 | 11 | `response/nci_trial.rs`, `nci_detail.rs`, `nci_phase.rs` |
| Biomarker, organization, grant | 7 | 1 | 8 | `response/biomarker.rs`, `organization.rs`, `grant.rs` |
| Article | 12 | 2 | 14 | `article/indexing.rs`, `response/article*.rs`, `response/article/*.rs` |
| Protein | 3 | 0 | 3 | `protein/response.rs` |
| Pathway | 0 | 1 | 1 | `response/pathway.rs` |
| Phenotype | 3 | 2 | 5 | `phenotype/mod.rs` |
| Cell line | 1 | 3 | 4 | `cell_line/response.rs` |
| Study (cBioPortal) | 4 | 0 | 4 | `study/response.rs`, `study/structural_variants.rs` |
| Author, PGx | 0 | 0 | 0 | already BioData |
| **`biomcp-types` total** | **174** | **48** | **222** | of 767 declared types |
| Adapter carriers (`biomcp-adapters`) | 9 | 6 | 15 | `gnomad/variant.rs`, `clingen/mod.rs`, `cbioportal/map.rs`, `semantic_scholar/search.rs`, `mydisease/native.rs`, `litvar/mod.rs` |
| **Grand total** | **183** | **54** | **237** | |

Wrappers that stay in `biomcp-types`: **545**.

| Wrapper kind | Count | Reason they stay |
|---|---|---|
| Reply cards, pages, sections and computed aggregates | 252 | Hold BioData records plus paging, status, section lists, counts BioMCP computed |
| Requests, selectors, command types, research tools | 184 | What the user asked; BioMCP's command surface |
| Local store, keys, health, help, schema catalog, PDF text windows | 51 | BioMCP's own machine state and documents it read |
| BioMCP vocabularies (match class, state, unit, order) | 33 | Words BioMCP chose, not a publisher's |
| Envelope, status, problem, next step, source identity, timestamps, paging | 25 | The reply contract itself |

In `biomcp-adapters`: 232 `pub` types, of which 15 carry content (above) and 217 are adapter results (a BioData or `biomcp-types` value plus problems, refusals, native paging) or exposed decode rows. A further 538 non-`pub` types are decode rows for the source's own wire format; they are legitimate and private (wrapper kind "wire row").

### Content types by family

Each line is `Type` then the mark; for R, the BioData type it should use.

**Adverse events (14).** R: `AdverseEventDrug` (`FaersDrug`), `AdverseEventReaction` (`FaersReaction`), `AdverseEventDevice` (`MaudeDevice`), `AdverseEventNarrativeItem` (`MaudeNarrative`), `AdverseEventFaersCard` (`FaersReport` head), `AdverseEventMaudeCard` (`MaudeReport` head), `AdverseEventHeader` (the same two heads), `AdverseEventPatient`, `AdverseEventReporter`, `AdverseEventUnmappedCode` (all three exist only to carry the seven `_label` words; they go when BioData types the codes as it did seriousness). M: `VaersRow`, `VaersNotice`, `VaersScope`, `VaersSummary`.

**Diagnostics (16).** R: `GtrHeader`, `GtrCard`, `GtrNativeStatus`, `DiagnosticLaboratory` (all `GtrTestVersion`); `DiagnosticPmaHeader`, `DiagnosticPmaRegulatory` (`DeviceSubmission`); `DiagnosticGeneRow` (`GtrGeneRelation`), `DiagnosticConditionRow` (`GtrConditionRelation`), `DiagnosticConditionReference` (`GtrConditionReference`); `CompanionShared`, `CompanionLinks` (`CompanionIndividualCells`, `CompanionGroupCells`). M: `GtrLabAddress`, `GtrLabCertification`, `DiagnosticClearance`, `DeviceRecallHeader`, `DeviceRecallCard`.

**GWAS (11).** M: `GwasAssociation`, `GwasEffectAllele`, `GwasCatalogAllele`, `GwasCatalogAlleleKind`, `GwasTrait`, `GwasStudy`, `GwasStudySample`, `GwasLocus`, `GwasReportedGene`, `GwasAncestry`, `GwasCountry`.

**Gene (22).** M: `ClinGenGene` (split: dosage values move, the two source statuses stay), `ClinGenActionability`, `ClinGenActionabilityRow`, `ClinGenActionabilityPair`, `ClinGenGeneDosage`, `ClinGenValidity`, `ClinGenRegion`, `ClinGenRegionDosage`, `GenccSubmission`, `Constraint`, `GeneExpression`, `TissueNtpm`, `CancerPtpm`, `RnaAbundance`, `RnaUnit`, `Oncokb`, `OncokbCard`, `OncokbTranscript`, `OncokbGeneType`, `CivicGene`, `WithdrawnGene`. R: `GeneHeader` (`Gene`).

**Variant (49).** Assertions, M: `VariantAssertion`, `UnmappedAssertion`, `AssertionDetail`, `AssertionCondition`, `AssertionConditionRelationship`, `AssertionDocument`, `AssertionAssessment`, `AssertionKind`, `AssertionDomain`, `ClinvarIncluded`. CIViC, M: `CivicProfile`, `CivicProfileName`, `CivicMember`, `CivicStatement`, `CivicCommonStatement`, `CivicNativeClaim`, `CivicTherapy`, `CivicStatus`, `CivicKind`, `CivicSignificance`, `CivicFeatureType`; R: `CivicCondition` (`Concept`). OncoKB, M: `VariantOncokb`, `OncokbVariantRecord`, `OncokbCitation`; R: `OncokbConcept` (`Concept`). Hotspots, M: `HotspotRecord`, `HotspotAlternate`. Population, M: `VariantPopulation`, `GnomadCounts`. Predictors, M: `CosmicRecord`, `PredictorContext`; R: `CosmicCoordinates` (`GenomicInterval`). AlphaGenome, M: `AlphaGenomeOntology`, `AlphaGenomeBiosample`, `AlphaGenomeTrack`, `AlphaGenomeGene`, `AlphaGenomeValue`, `AlphaGenomeScalar`, `AlphaGenomeStrand`, `AlphaGenomeOntologyType`, `AlphaGenomeBiosampleType`, `AlphaGenomeEndedness`, `AlphaGenomeDataType`, `AlphaGenomeNonfiniteKind`; R: `AlphaGenomeVariant` (`vcf::Site`), `AlphaGenomeInterval` (`GenomicInterval`). Others, M: `VariantTranscript`; R: `RecurrenceStudy` (`StudyHeader`).

**Disease (6).** M: `DiseaseSite`, `OrphanetPrevalence`, `OrphanetEpidemiology`, `HpoGeneLink`, `HpoDiseaseMatch`. R: `DiseaseCurationGene` (`SourceGeneRef`).

**Drug (29).** Drugs@FDA, M: `DrugFdaProduct`, `DrugFdaIngredient`, `DrugFdaSubmission`, `DrugFdaProperty`, `DrugFdaDocument`, `DrugFdaOriginalApproval`, `DrugFdaLatestSubmission`. Recalls, M: `DrugRecallHeader`, `DrugRecallCard`, `DrugRecallClassification`. WHO, M: `DrugWhoRow`, `DrugWhoCard`, `DrugEssentialMedicineListing`, `DrugEssentialMedicineDecision`. FDA safety, M: `DrugSafetyCommunication`, `DrugSafetySignal`, `DrugWithdrawal`. Purple Book, M: `PurpleBookPresentation`, `PurpleBookProduct`, `PurpleBookReference`, `PurpleBookLicense`. Identity and labels, M: `DrugMarket`, `LabelVersion`, `DateRoleLabel`; R: `DrugHeader` (`DrugIdentity`), `DrugCard` (`DrugIdentity`, `DrugProduct`), `DrugIndicationRow` (`DrugIndicationClaim`), `DrugCivicProfile`, `DrugCivicMember` (the moved CIViC types).

**Trial, ClinicalTrials.gov (25).** M: all 15 in `response/trial_results.rs` (`TrialPostedCard`'s `results_first_posted`, `enrollment` and `why_stopped`; `TrialEnrollment`; `TrialResultRecord`; `TrialPostedOutcome`; `TrialResultGroup`; `TrialResultDenominator`; `TrialResultCount`; `TrialResultClass`; `TrialResultCategory`; `TrialResultMeasurement`; `TrialResultAnalysis`; `TrialAdverseEvents`; `TrialEventGroup`; `TrialEvent`; `TrialEventStats`) and all 8 in `response/trial_flow.rs`. R: `TrialHeader` (`TrialProtocol`), `TrialEligibilityPage` (`TrialEligibility`).

**Trial, NCI (11).** M: `NciDisease`, `NciDiseaseRef`, `NciTrialBiomarker`, `NciMatchedSite`, `NciCriterion`, `NciIntervention`, `NciEligibilityStructured`, `NciTrialPhase`. R: `NciOutcome` (`TrialOutcome`), `NciArm` (`TrialArm`), `NciEligibility` (`TrialEligibility`).

**Biomarker, organization, grant (8).** M: `BiomarkerHeader`, `BiomarkerCard`, `Organization`, `Grant`, `GrantInstitute`, `GrantOrganization`, `GrantInvestigator`. R: `OrganizationCoordinates` (`TrialCoordinates`).

**Article (14).** M: `Indexing`, `Tldr`, `Citations`, `AnnotatedEntity`, `FigureCaption`, `SupplementFile`, `LitVarCandidate`, `ArticleSentence`, `PdfLink`, `OpenAccessStatus`, `CitationIntent`, `AnnotationKind`. R: `ArticleKey` (`ArticleIdentity`), `ArticleItem` (`ArticleCitation` plus search fields).

**Protein (3).** M: `ProteinInteraction`, `InteractionEvidence`, `ProteinChemblTarget`.

**Pathway (1).** R: `PathwayHeader` (`Pathway`).

**Phenotype (5).** M: `PhenotypeMatch`, `PhenotypeBestMatch`, `PhenotypeMatchMethod`. R: `PhenotypeMatchTerm` (`PhenotypeHeader`), `PhenotypeAncestor` (`PhenotypeHierarchyLink`).

**Cell line (4).** M: `CellLineChemblRecord`. R: `CellLineHeader`, `CellLineCard` (`CellLineIdentity`, `CellLineEntryDates`), `CellLineRelease` (`Attribution`).

**Study (4).** M: `StudyMutation`, `StudySample`, `StudyStructuralVariant`, `StudyCopyNumber`.

**Adapter carriers (15).** `gnomad/variant.rs`: `Variant`, `Va`, `CohortFrequency`, `Derivation`, `Cohort`, `Subset`, `Group` (M, with `GnomadCounts`); `clingen/mod.rs` `Dosage` (M, with the ClinGen types); `cbioportal/map.rs` `Mutation` (M, with the study types); `semantic_scholar/search.rs` `ExternalIds` (R, `ArticleIdentity`) and `Author` (R, `AuthorByline`); `mydisease/native.rs` `Component`, `Value`, `Reference` (R, `Disease` and its relations); `litvar/mod.rs` `Variant` (R, `RsId` and text).

### Wrappers a reader might doubt, with the reason each stays

- `ClinVarGeneCounts`, `ClinVarGermlineCounts`, `ClinVarReviewCounts`: totals of BioMCP's own ClinVar searches.
- `TrialSiteCounts`, `TrialSiteCount`, `AdverseEventReactionCount(s)`, `AdverseEventReceivedCount`, `AdverseEventIdentityCounts`, `PathwayGeneCount`, `PathwayNamespaceCount`, `DiagnosticProductCodeCount(s)`, `PurpleBookDesignationCount`, `DrugLevelCount`: aggregates.
- `VariantComponent`, `ComponentTerms`, `ComponentUpload`, `ComponentLabel`, `OrphadataExportAttributions`, `StudySnapshot`, `SyncResult`, `WikiPathwaysCatalogReceipt`: source identity, licence terms, snapshots.
- `NormalizationResult`, `NormalizationField`, `NormalizationMessage`, `TranscriptFit`, `DrugNameResolution`, `GeneResolution`, `GeneIdentity`, `Match`, `TrialConditionResolution`: name-resolution traces.
- `TextPart`, `FullText`, `TextContent`, `TextHit`, `SheetRow`, `FirstSheetRow`, `CellFragment`, `SheetInfo`, `SupplementContent`, `EvidenceContext`, `EvidenceParagraph`, `CitationContexts`, `DrugLabelText`, `DrugLabelFragment`, `DrugLabelExcerpt`, `DrugLabelMatches`, `NciTextPage`, `TrialDocumentText`, `PdfText`: windows over text BioMCP read, with offsets.
- `DrugLabelHistory`, `LabelVersionMatch`, `VariantRecurrence`, `TrialEligibilityArm`: answers BioMCP computes by reading.
- `HotspotMembership`, `CivicMembership`, `CosmicIdentity`, `DecisionReading`, `DrugMarketState`, `LabelVersionState`, `WhoDateStatus`: match classes and states BioMCP assigns.
- `TrialSite` (BioData `TrialLocation` plus a distance), `ProteinFeatureRow` (BioData `UniProtFeature` plus a coordinate convention), `GwasStudyRow` (study plus a count), `AuthorPublication`: already wrap a BioData value.

## 2. The mechanical guard

**Where.** A new ratchet `crates/biomcp/tests/ratchets/content_types.rs`, registered in `crates/biomcp/tests/ratchets.rs`, so it runs in `make ratchets` and therefore in `make landing-gate` and `make handoff-check`. It reads source with the ratchets' existing `tokens` helper, like `module_shape.rs` and `adapter_values.rs`; it needs no new dependency. Its data sits beside it:

- `crates/biomcp/tests/ratchets/content_types/wrappers.txt`: one line per wrapper, `crate/src/path.rs::Type | kind | reason`. `kind` is one of a closed set in the ratchet: `request`, `envelope`, `status`, `paging`, `aggregate`, `source-identity`, `local`, `name-resolution`, `text-window`, `match`, `section-holder`, `adapter-result`.
- `crates/biomcp/tests/ratchets/content_types/pending/FAMILY.txt`: one file per family batch below, listing the content types not yet moved, with a first line `max: N`. One file per family so parallel tickets never edit the same file.

**What it scans.** In `crates/biomcp-types/src`: every `struct`, `enum` and `type` alias of any visibility, and every enum declared through `wire_enum!`, `native_enum!`, `canonical_enum!` or `text_value!`. In `crates/biomcp-adapters/src`: every `pub struct` and `pub enum`. Non-`pub` adapter types are the source's wire rows and are exempt by rule.

**Rules it enforces.**

1. Every scanned type is named exactly once, in `wrappers.txt` or in one `pending` file. A new type on neither list fails with "declare this content in BioData, or list it as a wrapper with a kind and a reason".
2. A listed type that no longer exists fails, so a list cannot rot.
3. A `pending` file never has more lines than its `max`, and `max` may only fall (the same "never raise" rule as `module_shape.rs`).
4. The field rule, which stops content hiding inside a "wrapper". For each wrapper struct, every field's type, after `Option`, `Box`, `Vec`, slices, `Section`, `Capped` and `Mapped` are stripped, must be a BioData type, another listed wrapper, or a plain value (`bool`, an integer, `f64`, `String`, `Box<str>`, `Text`, `Markdown`) whose field name is in a short closed list of consumer words kept in the ratchet (`offset`, `total`, `returned`, `index`, `count`, `fetched`, `acquired`, `page`, `next`, `hint`, `notice`, `note`, `source_query`, `path`, `bytes`, `sha256`, `text`, `url`, and the like), or is named as `Type.field | reason` in `wrappers.txt`. For a wrapper enum declared by macro, `kind` must be `request`, `status`, `match` or `paging`.
5. A unit test in the ratchet builds a temporary tree with one new struct holding `classification: Text` and shows the check fails; and one holding only `items: Box<[biodata::Gene]>` and `total: u64` and shows it passes.

**How the list shrinks.** The guard ticket seeds `wrappers.txt` with today's 545 `biomcp-types` wrappers and 217 adapter results, and the `pending` files with the 237 content types, from `biodata-move-classification.json`. Each family ticket deletes its lines and lowers its `max` to what remains (0 when done). The closing ticket deletes the `pending` directory and the code that reads it. The final state is one list, `wrappers.txt`, and rules 1, 2 and 4 for good.

**Unknown until built.** Rule 4 will name every plain field on today's wrappers that is not in the closed word list. I could not measure that number without writing the ratchet. If it is more than about 150 `Type.field` exceptions, the guard ticket should record them as the starting exceptions and let the family tickets remove their own, not block on judging each.

## 3. The ticket set

### How every family pair works (common to tickets A to N)

- **BioData half.** Add the types to the named BioData module as plain records: `missing_docs` is denied and every field needs a description (BioData 0031), each type gets a schema ID in `schemas/ids.json` and a case in `crates/biodata/tests/schema_ids.rs`. Do not hand-merge generated files: the BioData lander runs `make update-schemas && make update-typescript` once on the merged batch. Proof: `make gate` through `pm job`; a round-trip test from one recorded or synthetic value per record. Fixtures follow BioData's `AGENTS.md`: synthetic, or a source whose licence allows republishing; nothing from OncoKB or COSMIC.
- **Core half.** The adapter builds the BioData value; the `biomcp-types` struct is deleted, or kept as a wrapper that holds the BioData value under `#[serde(flatten)]` plus its paging and status fields; one public `SOURCE::to_RECORD(bytes) -> Result<biodata::RECORD, ConvertError>` per source in the batch, called by the adapter and added as an arm to `crates/biodata-convert-example/src/main.rs` (ticket 1401's pattern); the family's `pending` file goes to `max: 0`; the dropped-field list for each source in `crates/biomcp-adapters/tests/dropped_fields/` is rechecked.
- **Keeps, unless the ticket says otherwise.** Every JSON field name and value in replies; every `biomcp.*` reply schema ID (its version rises only if `make schema-release-check` says the document changed incompatibly); Markdown output; every existing case in `tests/cases/FAMILY/` passes with no expectation edits. **Always changes:** the schema ID of each moved type that is registered on its own, from `biomcp.NAME/N` to `biodata.NAME/1`, because `tests/schemas/ownership.rs` requires it; and `$defs` names inside reply schemas.
- **Proof, core.** `make schema-generate` then `git diff --exit-code crates/biomcp-types/schemas` clean after commit; `cargo test --locked -p biomcp --test ratchets content_types`; `cargo test --locked -p biomcp --test cases FAMILY/`; `cargo run -p biodata-convert-example -- SOURCE FIXTURE` for each new function; one `make handoff-check` through `relay ticket check` on the handed-off revision. The lander runs `make landing-gate` once per batch.
- **The pin.** A developer pins the core ticket branch to the paired BioData ticket branch's commit in three places (`Cargo.toml` `rev`, `Cargo.lock`, `deny.toml` `allow-git`). That pin is throwaway. Only the lander changes the pin on core main, once per wave, to the BioData main commit that holds the wave's batch (December 3 did exactly this: `b7418344a`, `ccac706dc`). Core main re-pins three times in total, not fourteen.
- **Files every core ticket touches (merged by the lander, line-level).** `crates/biomcp-types/src/lib.rs` and `src/response/mod.rs` (re-exports), `crates/biomcp-types/tests/schemas/*.rs` (contract registrations), `crates/biomcp-types/schemas/` (generated; the lander regenerates on the merged batch), `crates/biodata-convert-example/src/main.rs`, the three pin lines. **Files every BioData ticket touches:** `crates/biodata/src/lib.rs`, `schemas/ids.json`, `crates/biodata/tests/schema_ids.rs`, the reconciliation inventory checked by `scripts/check-reconciliation.py`, and `sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md`.

Sizes: S under half a day, M about a day, L more than a day, for one developer agent with a 17-minute gate. Evidence: on December 3 three partial family moves took 2 to 5 hours of development each on the core side (50 to 74 files) and landed as one batch about 6 hours after filing.

### Wave 0: before any family starts (serial, half a day)

**0-1 (core). Guard against new content types in core.** Outcome: `make ratchets` fails when a struct or enum is added to `biomcp-types`, or a `pub` one to `biomcp-adapters`, that is on neither the wrapper list nor a pending list. Starts from: `crates/biomcp/tests/ratchets.rs`, `ratchets/module_shape.rs` (the ceiling pattern), `ratchets/source.rs` (`tokens`), and `biodata-move-classification.json`. Keeps: no product code changes; no reply changes. Proof: `cargo test --locked -p biomcp --test ratchets content_types`, including the two synthetic-tree unit tests of rule 5; `make handoff-check`. Depends on: nothing. Touches: `crates/biomcp/tests/ratchets.rs`, new `ratchets/content_types.rs` and `ratchets/content_types/`. Size: M (the seeding of rule 4's exceptions is the unknown).

**0-2 (BioData). The crate carries its published schema documents.** Outcome: with the `schema` feature, `biodata::schema::published()` returns each `(id, document)` pair, byte-identical to `schemas/*.schema.json`. Starts from: BioData `schemas/ids.json`, `crates/biodata/tests/schema_ids.rs`, the `check-public-schemas` Make target. Keeps: every existing ID and document. Proof: a test that compares each returned document with its file; `make gate`. Depends on: nothing. Touches: one new module, `lib.rs`. Size: S. Additive, so it lands with a notice.

**0-3 (core). One document per `biodata.*` schema ID** (audit finding 3). Outcome: `biomcp schema biodata.NAME/N` prints BioData's published document byte for byte, for every `biodata.*` ID core serves. PM decision to record in the ticket: core stops generating its own copies of the 83 `biodata.*` documents and serves BioData's; the reply-flavoured definitions (open enums, `Reply_*` names) live only inside `biomcp.*` reply documents. Starts from: `crates/biomcp-types/tests/schemas/registry.rs` (`common_registry`), `tests/schemas/generation.rs`, `crates/biomcp/build.rs`, `crates/biomcp-types/schemas/` (83 files whose `$id` starts `biodata.`). Keeps: all 246 `biomcp.*` documents unchanged; the IDs. Changes: 40 `biodata.*` documents core serves become BioData's text. Proof: a new test comparing each served `biodata.*` document with `biodata::schema::published()`; `make schema-release-check`; `cargo test --locked -p biomcp --test cases schema/`. Depends on: 0-2, and pin bump 1. Touches: the schema registry and `build.rs`, which every family ticket also registers into, so it lands before wave 1 starts. Size: M.

0-1 runs in parallel with 0-2 then 0-3. Wave 0 ends with core landing gate 1 and pin bump 1.

### Wave 1: seven pairs in parallel (lands as one BioData batch, then one core batch)

Each pair is two tickets: `X-b` in BioData, `X-c` in core. `X-c` depends on `X-b`, 0-1 and 0-3.

**A. Adverse events and VAERS.** Outcome: FAERS and MAUDE replies carry BioData's `FaersDrug`, `FaersReaction`, `MaudeDevice`, `MaudeNarrative` and report heads, VAERS replies carry a BioData count table, and no `_label` field remains. BioData half (S): type the patient sex, age unit, reporter qualification, drug role, action taken and reaction outcome codes as `FaersSeriousness` was typed (native code kept); split a report head from `FaersReport` and `MaudeReport` so a card can hold it without the row lists; add `adverse_event::vaers` (4 types; cells stay text maps). Core half (M): `adverse_event/response.rs`, `adverse_event/response/rows.rs`, `adverse_event/vaers.rs`; `crates/biomcp-query/src/adverse_event_maude/rows.rs`; adapters `faers`, `maude`, `vaers`. JSON changes: the seven `_label` fields are replaced by BioData's typed code objects; `model` and `catalog` become `model_number` and `catalog_number`; narrative rows gain `kind_code`. Everything else keeps its name. This completes 1394's written outcome. Collides with: nothing in this wave.

**B. Diagnostics.** Outcome: GTR, PMA, 510(k), device-recall and companion-diagnostic replies are BioData records in BioMCP wrappers. BioData half (M): rename `GtrTestVersion`'s native field names to BioData's own (decision 2) and add laboratory address, certifications, directors and URLs; add a 510(k) clearance record, a device recall record; keep `DeviceSubmission`. This renames existing fields, so BioData's PM orders it (the second consumer is unlikely to use it; confirm). Core half (M): `response/diagnostic.rs`, `device_recall.rs`, `diagnostic_companion.rs`, `gtr_relations.rs`; adapters `gtr`, `fda_pma`, `fda_510k`, `fda_device_recall`, `fda_cdx`. JSON: unchanged if decision 2 is taken as recommended. Collides with: nothing.

**C. GWAS and population counts.** Outcome: GWAS associations, studies, loci and ancestries, and gnomAD group counts, are BioData records. BioData half (S): `gwas` module gains 11 types; `variant::population` gains the group count record extending `PopulationFrequency`. Core half (M): `gwas/response.rs`, `response/variant_population.rs` (both the GWAS and gnomAD halves, which is why they are one ticket); adapters `gwas`, `gnomad` (7 carriers). JSON: unchanged. Collides with: nothing, provided ticket I leaves `variant_population.rs` alone.

**D. Gene sections.** Outcome: ClinGen, GenCC, constraint, expression, OncoKB gene, CIViC gene and withdrawn-gene content are BioData records. BioData half (M): new `gene::annotations`; validity and GenCC records extend `DiseaseAssociation` as the move list says. Core half (M): `response/gene/*.rs`, `response/gene_discovery.rs`, `response/disease_validity.rs` (it embeds the validity and GenCC types); adapters `clingen`, `gencc`, `gnomad` constraint, `hpa`, `oncokb` gene, `civic` gene, `hgnc`. JSON: unchanged. Collides with: C on `crates/biomcp-adapters/src/gnomad/` (different files: `mod.rs` constraint against `variant.rs`); F on nothing if F leaves `disease_validity.rs` to D.

**E. NCI trial sections, biomarkers and organizations.** Outcome: no reply field is named in NCI's words and no `Nci*` content struct remains; NCI arms, outcomes and eligibility are BioData's `TrialArm`, `TrialOutcome`, `TrialEligibility`. BioData half (S): extend `trial_detail.rs` with the NCI-only values (disease with lead flag and inclusion indicator, biomarker, structured eligibility numbers, intervention concept, criterion order, matched site), an NCIt concept record for biomarkers, an organization record using `TrialCoordinates`, the NCI phase vocabulary. Core half (M): `response/nci_trial.rs`, `nci_detail.rs`, `nci_phase.rs`, `biomarker.rs`, `organization.rs`; adapter `nci`. JSON changes (decision 1): `nci_thesaurus_concept_id` becomes `ncit_id`, `inclusion_indicator` becomes `inclusion`, `is_lead_disease` becomes `lead`, `org_*` loses its prefix, NCI outcome `name`/`timeframe`/`type_code` become `measure`/`time_frame`/`kind` with the native code kept. This completes 1393's written outcome. Collides with: K on BioData's trial files (E owns `trial_detail.rs`; K adds a new `trial_results.rs`).

**F. Disease, phenotype and pathway leftovers.** Outcome: SEER sites, Orphanet epidemiology, HPO disease matches, Monarch phenotype matches and pathway search rows are BioData records. BioData half (S): 8 new types across `disease` and `phenotype`. Core half (M): `response/disease.rs`, `disease_hpo.rs`, `phenotype/mod.rs`, `response/pathway.rs`; adapters `seer`, `orphadata`, `hpo`, `monarch`, `mydisease` (3 carriers), `reactome`, `wikipathways`. JSON: unchanged. This completes the disease half of 1396. Collides with: D (see D).

**G. Protein, cell line, study and grant leftovers.** Outcome: STRING interactions, ChEMBL targets and cell records, cBioPortal sample, mutation, copy-number and structural-variant rows, and NIH grants are BioData records; `CellLineHeader` and `CellLineCard` hold `CellLineIdentity`. BioData half (S): about 13 small types, a new `grant` module. Core half (M): `protein/response.rs`, `cell_line/response.rs`, `study/response.rs`, `study/structural_variants.rs`, `response/recurrence.rs` (`RecurrenceStudy`), `response/grant.rs`; adapters `string_db`, `chembl`, `cellosaurus`, `cbioportal`, `nih_reporter`. JSON: unchanged. Collides with: nothing.

Wave 1 ends with BioData batch gate 1, pin bump 2, core landing gate 2.

### Wave 2: seven pairs in parallel (development can start on day 1; lands after wave 1)

**H. ClinVar and ClinGen variant assertions.** BioData half (M): `variant::statement` gains the assertion record, detail, condition with database and accession, condition relationships, the evidence-repository document and assessments, record kind and domain vocabularies, the included-in relation. Core half (M): `response/variant_assertions.rs`; adapters `clinvar`, `erepo`. JSON: unchanged. Collides with: I on BioData's `variant/statement/` (H and I add separate files).

**I. CIViC and OncoKB statements.** BioData half (M): CIViC profile, member, claim and its four vocabularies; OncoKB variant record and citation, in neutral names, with no OncoKB data in fixtures (decision 4). Core half (L): `response/variant_civic.rs`, `civic_vocabulary.rs`, `variant_oncokb.rs`, `drug/civic.rs` (`DrugCivicProfile`, `DrugCivicMember` reuse the moved types); adapters `civic`, `oncokb`. JSON: unchanged. L because CIViC claims feed both the variant and drug routes and two paging paths. Collides with: L and M on the `drug/` folder (I owns `drug/civic.rs` only).

**J. Other variant content.** Hotspots, COSMIC record, predictor context, AlphaGenome (12 types and 6 vocabularies), transcript rows. BioData half (S). Core half (M): `response/variant_hotspots.rs`, `predictor.rs`, `response/alphagenome*.rs`, `response/variant.rs`; adapters `hotspots`, `myvariant`, `alphagenome`. JSON: `CosmicCoordinates`, `AlphaGenomeVariant` and `AlphaGenomeInterval` become BioData's interval and site shapes (field names change: `start`/`end` to BioData's `span`); otherwise unchanged. Collides with: nothing.

**K. ClinicalTrials.gov results, flow, header and eligibility.** BioData half (M): a new `trial_results.rs` with the 23 result and flow types moved as they are, and `TrialProtocol` gains `results_first_posted`, `enrollment`, `why_stopped`, `acronym`, `official_title`. Core half (L): `response/trial_results.rs`, `trial_flow.rs`, `trial_get.rs` (`TrialEligibilityPage` holds `TrialEligibility`), `trial_header.rs` (`TrialHeader` holds `TrialProtocol`); adapter `ctgov`. JSON: unchanged if the header flattens the protocol and keeps `nct_id` (decision 3); otherwise `nct_id` becomes `id`. L for volume and because `TrialHeader` is in ten files.

**L. Drug identity, card, indications, markets and label versions.** BioData half (S): a market authorization summary, a label version record, the date-role vocabulary; `DrugIdentity` gains what `DrugHeader` copies (`version`, `effective_date`, `application_numbers`, `route`). Core half (L): `drug/response.rs`, `drug/indication.rs`, `drug/markets.rs`, `drug/history.rs`. `DrugHeader` is named in 53 files and the drug query module is where the December wrong answers clustered, so the type keeps its name and JSON and only its insides change. JSON: unchanged. Must land alone in its batch half or first, per the plan's rule for a change that spans many routes. Collides with: M on `drug/response.rs` re-exports and `drug/sections.rs`; L lands first and M rebases.

**M. Drug regulatory records.** Drugs@FDA products and submissions, Purple Book, drug recalls, safety communications, safety signals, withdrawals, WHO prequalification and essential medicines (21 types). BioData half (M): `drug::regulatory` gains them; `DrugFdaSubmission` extends `AuthorizationEvent`. Core half (M): `drug/fda.rs`, `purple_book*.rs`, `recall.rs`, `dsc.rs`, `safety_signal.rs`, `withdrawal.rs`, `who.rs`, `eml.rs`; adapters `drugsfda`, `purple_book`, `fda_drug_recall`, `fda_dsc`, `fda_signals`, `fda_withdrawals.rs`, `who_pq`, `who_eml`. JSON: unchanged. Depends on: L-c for the shared files.

**N. Article sections.** Indexing, TLDR, citation counts, PubTator annotations, figure captions, supplement files, LitVar candidates, LitSense sentences, PDF links, three vocabularies; `ArticleKey` becomes `ArticleIdentity`; `ArticleItem` holds `ArticleCitation`. BioData half (S). Core half (M): `article/indexing.rs`, `response/article.rs`, `article_sections.rs`, `article_text.rs` (`FigureCaption` only), `response/article/pdf.rs`, `supplement.rs`; adapters `pubmed`, `semantic_scholar` (2 carriers), `icite`, `pubtator`, `litvar` (1 carrier), `litsense`, `europepmc`, `pmc_oa`. JSON: unchanged. This completes the article half of 1396. Collides with: nothing.

Wave 2 ends with BioData batch gate 2, pin bump 3, core landing gate 3 (L first, then the rest, if the lander splits it).

### Closing (serial, after wave 2)

**Z-1 (core). Close the guard and correct the records.** Outcome: `crates/biomcp/tests/ratchets/content_types/pending/` does not exist, the ratchet no longer reads it, and the repo's own records say what is true. Starts from: the ratchet; `sdlc/tickets/1393-*.md`, `1394-*.md`, `1396-*.md` (add one line each naming the ticket that completed the outcome; they are landed, so no rewrite); `sdlc/plan.md` "After 1.0" (the unqualified October 30 "Record shapes ... live in BioMCP" quote); `sdlc/planning/architecture.md` section 4; `ROADMAP.md`. Proof: `make ratchets`; `git grep -cE '^\s*pub (struct|enum) ' -- crates/biomcp-types` falls by well over 150; `make docs-check`. Depends on: every `-c` ticket. Size: S. This is audit finding 2.

**Z-2 (BioData). Close the move list.** Outcome: `sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md` has no row left in core, idea 0016 is closed, the README's list of records matches the modules, and the version is set (decision 7). Proof: `make gate`. Size: S.

**Z-3 (core). Reset the schema baseline at the tag** (audit finding 4). Outcome: `release/schema-baseline.json` names the main commit the release is cut from and the full schema count, the tag must generate exactly those schemas, `release/schema-reviews.json` is empty, and `release/qualification.md` has the step. Starts from: `scripts/schema_release.py`, `release/qualification.md` line 52, the release ticket. Proof: `make schema-release-check` passes on the tag with zero reviews. Depends on: Z-1. Size: S. Do it last: until then every family ticket is still compared with the November baseline, which is what makes `make schema-release-check` name each changed reply schema.

**Docs: no new ticket.** Open ticket 1432 already merges main into `ticket/0401-refresh-docs-site`, regenerates the BioData reference pages (1400) and re-records the site examples. Order 1432 after Z-1 and add one line: the BioData reference is regenerated from the final pin and every example whose reply changed (adverse events, NCI trials, the two variant coordinate shapes) is re-recorded.

### What runs in parallel and what is serial

- Parallel: 0-1 with 0-2; all seven pairs of wave 1; all seven of wave 2; a wave 2 pair may start development on day 1 if a developer is free.
- Serial: 0-2 then 0-3 then any `-c` ticket (schema registry); every `X-b` before its `X-c` can hand off (the developer builds both, against a branch pin); L-c before M-c (shared drug files); wave landings (one BioData batch, one pin bump, one core batch); Z-1, Z-3 and 1432 last.
- The only true cross-family file collisions are `response/variant_population.rs` (solved by putting gnomAD counts in C), `response/disease_validity.rs` (D owns it), `drug/` (I owns `civic.rs`, L before M), and BioData's `trial_detail.rs` (E owns it; K adds a new file).

## 4. The audit's findings 2, 3 and 4

- Finding 2 (1393, 1394, 1396 overstate): made true by E (1393), A (1394), F and N (1396); the records are corrected in Z-1.
- Finding 3 (one document per `biodata.*` ID): 0-2 and 0-3.
- Finding 4 (stale baseline): Z-3.

## 5. Decisions the PM must make before filing

1. **Do NCI-native field names become BioData names?** Recommend yes. Ticket 1393 already promised it, the December 3 decision says "naming fields in BioData's own words", and the weighing's rule is that a publisher's record keeps native values under BioData names. Cost: NCI trial replies change and their examples are re-recorded.
2. **Does BioData rename `GtrTestVersion`'s native field names?** Recommend yes, to the names core's reply already uses (`laboratory.name`, not `name_of_laboratory`), so the diagnostics JSON does not change and BioData is consistent with what 0029 did for FAERS. It is a change to an existing BioData record, so confirm the second consumer does not read it.
3. **Does the user-facing JSON change?** Recommend: field names stay wherever the wrapper can flatten the BioData record; they change only in A (labels, two MAUDE names), E (NCI names) and J (two coordinate shapes). Ian ruled no backwards-compatibility duty before 1.0, so this is to save re-recording, not a promise. Effect on `ticket/0401-refresh-docs-site`: its 231 recorded examples are re-recorded once, in 1432, after Z-1; only the adverse-event, NCI and AlphaGenome or COSMIC examples differ in content, and the schema reference pages regenerate.
4. **Do OncoKB and COSMIC shapes belong in the public BioData repo?** Recommend yes for the shapes, no for any data. A type that says "a level, a tumour type, a list of drugs, citations" is not the licensed content, and core, which is public, already publishes these shapes and their schemas. BioData's licensed-data ruling forbids data, excerpts and cases derived from them; so fixtures are synthetic and field names are BioData's, mapped onto `Statement` and `Concept` where they fit. If Ian reads the GENIE-model sentence ("copies none of its entities, attributes or value sets") as covering OncoKB's response attributes too, these two stay in core on the wrapper list with that ruling as the reason; ask him only if the PM is unsure.
5. **Does VAERS get BioData types?** Recommend yes, four small types. It is the one adapter with no BioData type at all, which is the exact case Ian's sentence names. The cells stay text maps because CDC WONDER returns a table of labelled cells.
6. **What happens to the seven `_label` words?** Recommend BioData types each code as a small record with the native code and a typed value, as it did for seriousness, and the labels go. The alternative, keeping labels as BioMCP display fields on a wrapper, leaves 1394 untrue.
7. **Does BioData need a version past 1.0.0?** Yes. The public repo has a `v1.0.0` tag at an older commit; main has since renamed records (0028, 0029) and this work adds about 180 types. Recommend setting the workspace version to 1.1.0 in Z-2, tagging the commit core pins, and core's manifest saying `=1.1.0` with the `rev`. Tags are routine under the 2026-11-11 agreement; a crates.io release still waits for Ian.
8. **Are counts BioMCP computes content?** Recommend no (`ClinVarGeneCounts`, site counts, reaction counts stay wrappers, kind `aggregate`), matching the November 1 list's "search aggregate".
9. **Public conversion functions for every source in a batch?** Recommend yes, inside each core ticket. "Mapping each source into BioData values first" is in the decision's first bullet and ticket 1401 covers only 8 of 78 sources. It adds about an hour per ticket.
10. **Move as is, or redesign while moving?** Recommend move as is: same field names and types unless decisions 1, 2 or 6 apply. Redesign (typed dates in trial results, typed scores) becomes BioData ideas for after 1.0. This is what keeps most tickets at M.
11. **Developers and landing.** Seven lanes per wave; the lander regenerates schemas and TypeScript on each merged batch; one `make handoff-check` per developer at the end, as the plan already says. Check with Jarvis that m5 can run seven handoff checks in an afternoon; if not, the lander's batch gate is the only full gate and developers run the focused commands named in each ticket.

## 6. A realistic total

- **Tickets:** 34. Wave 0: 3. Fourteen family pairs: 28 (14 in BioData, 14 in core). Closing: 3. Existing ticket 1432 carries the docs. That is 18 core tickets (3 L: I, K, L; 13 M; 2 S) and 16 BioData tickets (6 M; 10 S). The guard ticket becomes L if rule 4 needs many exceptions.
- **Critical path, in full gates:** core landing gate 1 (wave 0), BioData gate 1 and core gate 2 (wave 1), BioData gate 2 and core gate 3 (wave 2), core gate 4 (closing), the docs branch gate (1432), then release qualification (`make full-suite`, `make nightly-live-check`, one `make stress`, one persona recheck). Four core landing gates of about 17 minutes each are not the constraint; the L tickets and one likely bisect per wave are.
- **Days:** day 1, wave 0 lands and all fourteen pairs start; day 2, wave 1 lands; day 3, wave 2 lands; day 4, closing, docs re-record and qualification. Four working days with seven developers per wave if nothing bisects; plan for five.
- **The smallest subset that makes Ian's sentence true.** No family can be left out: any one-off struct left in core makes "no ancillary one-off data models" false. What can be left out is everything beyond the move itself: take decision 10 strictly and decline decisions 1, 2, 6 and 9. Every M type moves to BioData with its present names and fields, every R copy is replaced, VAERS gets its four types, the guard, 0-2/0-3 and Z-1 to Z-3 land. JSON then does not change at all, the docs examples need no re-recording beyond what 1432 already does, and the BioData halves shrink to S. That is the same 34 tickets at about two and a half days. It leaves undone: NCI field names stay NCI's (1393's sentence stays untrue, now inside a BioData type); the seven labels stay as wrapper fields (1394 stays untrue); GTR keeps native names in BioData while core's reply renames them in a wrapper, which is a copy by another name and the weakest point of the subset; public conversion functions stay at 8 of 78 sources. I recommend the full set: the difference is about a day and a half, and the subset leaves exactly the items the audit's finding 2 names.

## What I could not determine

- Anything that needs a build: whether a flattened BioData record reproduces each reply schema byte for byte, how many `biomcp.*` reply schema versions `make schema-release-check` will require to rise, and the number of rule 4 exceptions.
- BioData's `make gate` duration, and whether m5 can carry seven parallel handoff checks.
- Whether the second consumer reads `GtrTestVersion` (decision 2).
- Which of the 231 docs examples show an adverse-event, NCI or coordinate reply; I did not read the docs branch's examples.
- The classification is mine, by reading each struct's fields. About 20 marks are judgement calls between "content" and "aggregate or match"; the doubtful ones are listed in section 1 and the guard's rule 4 will force each to be stated with a reason.
