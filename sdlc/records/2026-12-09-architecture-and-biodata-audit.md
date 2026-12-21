# BioMCP core at the 1.0 release candidate: architecture, layering and maintainability

Read-only audit, 2026-12-09. Core: the core repository at `cc7514d4c` (the release candidate is `229d86bac` plus planning records). BioData: `genomoncology/biodata` at `59d5331fbaa3fa523dd0191853766eac0d3cb193` (pinned in `Cargo.toml:41` and `Cargo.lock:187`; read from a local checkout with `git show`; that commit is the tip of its `origin/main`). Nothing was built or run. Paths are relative to the core checkout unless they say otherwise.

## Verdict

The software is consistently layered, the command line and MCP share one definition of every command, and JSON and its schemas are generated from the types and checked on every test reply. Those three parts of Ian's sentence are true.

The BioData part is not true. Most of the biomedical content a user sees is still defined in BioMCP's own crate, not in BioData. The December 3 work moved the top-level record for four families (trials, FAERS and MAUDE reports, diseases, articles). Everything else on the November 1 move list is still in core: all 73 list entries I could check by name are still declared there, and the count of public types in the two core crates went from 856 on December 3 to 858 today. No ticket in either repository covers the rest.

So 1.0 as tagged today would meet the four tickets the PM wrote from the December 3 decision, and would not meet "there's a bio data structure that's complete; there's no ancillary one-off data models that are not part of the biodata model ecosystem". Ian needs to either hold 1.0 for the remaining moves or say in writing that 1.0 ships with them outstanding.

## Ranked findings

| # | Rank | Finding |
|---|---|---|
| 1 | BLOCKS 1.0 (as Ian states the bar; needs his ruling) | Most user-facing content models are one-off structs in core, not BioData types; no ticket covers them |
| 2 | SHOULD FIX BEFORE 1.0 | Tickets 1393, 1394 and 1396 are marked complete but the code does not match their written outcomes |
| 3 | SHOULD FIX BEFORE 1.0 | The same `biodata.*` schema ID names two different documents (BioData's and BioMCP's copy); 40 of 83 differ |
| 4 | SHOULD FIX BEFORE 1.0 | The schema release baseline is from November 5 (298 of 329 schemas); nothing says it is reset at the tag |
| 5 | AFTER 1.0 | `search trial --site-count` reads every matched trial with no cap; only the deadline stops it |
| 6 | AFTER 1.0 | Size limits are met by sitting on them; the drug query module is the hot spot |
| 7 | AFTER 1.0 | Small stale items: dependency allow list, architecture page, roadmap ticks, saved-file permissions |
| 8 | NO ACTION | Layering, CLI and MCP parity, JSON generation, lint hygiene, dependency hygiene |

## 1. Layering

The real layers, as Cargo and the code have them:

| Layer | Crate | Size (src only) | Depends on |
|---|---|---|---|
| Neutral values and records | `biodata` (git dependency, one pinned commit) | 182 files, 367 public types | serde, schemars, winnow |
| Requests, replies, source names, schemas | `biomcp-types` | 229 files, 33,364 lines, 617 public types | biodata |
| Decoding helpers | `biomcp-decode` | 3 files | quick-xml |
| Transport, cache, recording, bundles | `biomcp-fetch` | 88 files, 15,920 lines | types, decode |
| Source adapters (78 source folders) | `biomcp-adapters` | 644 files, 74,551 lines | biodata, types, decode, fetch (optional) |
| Entity behaviour, status, paging, store | `biomcp-query` | 328 files, 60,068 lines | biodata, types, fetch, adapters |
| Grammar, settings, MCP, output, Markdown view | `biomcp` (binary) | 162 files, 28,897 lines | biodata, types, fetch, query |

In good shape. The direction is enforced, not just described: `crates/biomcp/tests/ratchets/dependencies.rs` holds the allowed table, and `sdlc/planning/architecture.md` section 1 names the check for each rule. What I verified by reading:

- The binary never imports the adapters crate (`grep biomcp_adapters crates/biomcp/src` finds nothing). It reaches sources only through `biomcp_query`.
- One request path. `crates/biomcp/src/command/query.rs:5-40` takes a `biomcp_types::Request` and calls `biomcp_query::run_with_arm_projection`; the only branches are the four save commands, which write a file at the binary boundary (`crates/biomcp/src/save.rs`).
- Adapters do not format user output. The Markdown view is in the binary (`crates/biomcp/src/view/`) and renders serialized reply values.
- The types crate imports neither fetch nor adapters.

Where the code bends its own layering (all small):

- **Source-specific code in the shared contract crate.** `crates/biomcp-types/src/openfda.rs` (65 lines) is openFDA query escaping, and `predictor.rs`, `coverage.rs` and `response/nci_*.rs` carry source-specific shapes. The types crate is in practice "contracts plus request parsing plus some source rules", at 33,000 lines.
- **Source names in the binary.** About 60 non-test lines name a source directly: Purple Book file sync (`command/sync.rs`, `grammar/local.rs:286-324`), CIViC paging recovery (`grammar/recovery.rs:197-227`), per-source schema choice for `--fields` (`fields/select.rs:244-256`), and `retired/` (1,011 lines of fixed guidance for old command spellings).
- **A second projection inside the query layer.** For FAERS, MAUDE, GTR and PMA the adapter maps the source into a BioData record, and the query layer or the adapter then copies it into a different BioMCP struct with different field names before replying (`crates/biomcp-query/src/adverse_event_maude/rows.rs:4`, `crates/biomcp-adapters/src/gtr/map.rs:130`). This is the layering fault behind finding 1.
- **Transport knows source identities.** `biomcp-fetch` imports `biomcp_types::Source` and `Reason` (58 uses). A ratchet keeps provider names out of it, so this is a type dependency, not source logic.

## 2. BioData coverage

### What each family returns

"BioData record" means the user-facing JSON object is a BioData type (possibly flattened into a BioMCP wrapper that adds paging, status or next steps). "Local" means a struct declared in `crates/biomcp-types/src` that holds biomedical content. Paths below are under `crates/biomcp-types/src/`.

| Family | Top-level record | Sections and rows | One-off content models local to core |
|---|---|---|---|
| Gene | BioData `Gene` (`GeneResolution`) | All sections local | `response/gene/`: `ClinGenGene`, `ClinGenValidity`, `ClinGenGeneDosage`, `ClinGenActionability` (+3), `ClinGenRegion`, `ClinGenRegionDosage`, `GenccGene`, `GenccSubmission`, `Constraint`, `GeneExpression`, `TissueNtpm`, `CancerPtpm`, `RnaAbundance`, `Oncokb`, `OncokbCard`, `OncokbTranscript`, `CivicGene`, `ClinVarGeneCounts` (+2); `response/gene_discovery.rs`: `WithdrawnGene` |
| Variant | BioData `Variant`, `Statement`, `PopulationFrequency`, `PredictorScore` | Mixed | `response/variant_assertions.rs`: `UnmappedAssertion`, `AssertionDetail`, `AssertionCondition`, `AssertionConditionRelationship`, `AssertionDocument`, `AssertionAssessment`; `variant_civic.rs`: `CivicNativeClaim`, `CivicCondition`, `CivicTherapy`, `CivicMember`; `variant_oncokb.rs`: `OncokbVariantRecord`, `OncokbCitation`, `OncokbConcept`; `variant_hotspots.rs`: `HotspotRecord`, `HotspotAlternate`; `variant_population.rs`: `GnomadCounts`; `predictor.rs`: `CosmicRecord`, `CosmicCoordinates`, `VariantConservation`; `alphagenome.rs`: 8 types; `variant.rs`: `VariantTranscript`; `recurrence.rs`: `RecurrenceStudy` |
| Disease | BioData `Disease` (flattened into `DiseaseCard`), `DiseaseConcept` | Mostly BioData (`DiseaseRelation`, `DiseaseAssociation`, `DiseaseSynonym`, `DiseaseStatistic`) | `response/disease.rs`: `DiseaseSite`, `OrphanetPrevalence`, `OrphanetEpidemiology`, `OrphadataExportAttributions`; `disease_validity.rs`: `DiseaseCuration`, `DiseaseCurationGene`; `disease_hpo.rs`: `HpoTermMatch`, `HpoGeneLink`, `HpoDiseaseMatch` |
| Drug | Local `DrugHeader` and `DrugCard`, built from BioData `DrugId`, `DrugIdentityRelation` | Targets, indications, interactions, xrefs use BioData claims; regulatory sections are local | `drug/fda.rs`: `DrugFdaProduct`, `DrugFdaIngredient`, `DrugFdaSubmission`, `DrugFdaProperty`, `DrugFdaDocument` (+3); `recall.rs`: `DrugRecallHeader`, `DrugRecallCard`; `who.rs`: `DrugWhoRow`, `DrugWhoCard`; `eml.rs`: 3 types; `dsc.rs`: `DrugSafetyCommunication` (+1); `safety_signal.rs`: `DrugSafetySignal`; `withdrawal.rs`: `DrugWithdrawal`; `markets.rs`: `DrugMarket`; `history.rs`: `LabelVersion`; `purple_book_product.rs`: `PurpleBookProduct`, `PurpleBookReference`; `response.rs`: `DrugLabelText`, `DrugLabelFragment`; `civic.rs`: `DrugCivicClaim` (+2) |
| Trial (ClinicalTrials.gov) | Search row is local `TrialHeader` (BioData small values); detail uses BioData `TrialArm`, `TrialOutcome`, `TrialLocation`, `TrialReference`, `TrialDocument` | Results sections all local | `response/trial_results.rs`: 15 types (`TrialPostedCard`, `TrialResultRecord`, `TrialResultMeasurement`, `TrialAdverseEvents`, ...); `trial_flow.rs`: 8 types (`TrialParticipantFlow`, `TrialBaseline`, ...); `trial_get.rs`: `TrialSite`, `TrialEligibilityArm` |
| Trial (NCI) | BioData `TrialProtocol` flattened into local `NciTrial` | All sections local, NCI field names | `response/nci_trial.rs`: `NciDisease`, `NciDiseaseRef`, `NciTrialBiomarker`, `NciMatchedSite`; `nci_detail.rs`: `NciEligibility`, `NciEligibilityStructured`, `NciCriterion`, `NciOutcome`, `NciArm`, `NciIntervention` |
| Article | BioData `Article` and `ArticleCitation` (wrapped) | Local | `article/indexing.rs`: `Indexing`; `response/article_sections.rs`: `Tldr`, `Citations`, `AnnotatedEntity`; `article_text.rs`: `TextPart`, `FigureCaption`; `article/supplement.rs`, `article/evidence.rs`: 10 types; `response/article.rs`: `ArticleKey`, `LitVarCandidate`, `ArticleSentence` |
| Author | BioData author records (17 types) | Mostly BioData | `author/response.rs`: `AuthorPublication`, `AuthorLiterature` |
| Protein | BioData `ProteinHeader` and 14 more | Mostly BioData | `protein/response.rs`: `ProteinInteraction`, `InteractionEvidence`, `ProteinChemblTarget`; `protein/features.rs`: `ProteinFeatureRow` |
| Pathway | BioData `Pathway` | BioData members and events | `response/pathway.rs`: `PathwayHeader` (search row, duplicates part of `Pathway`), `PathwayGeneCount`, `PathwayNamespaceCount` |
| Phenotype | BioData `PhenotypeCard` | BioData | `phenotype/mod.rs`: `PhenotypeMatch`, `PhenotypeBestMatch`, `PhenotypeMatchTerm`, `PhenotypeAncestor` |
| Adverse event (FAERS) | Local `AdverseEventHeader` and `AdverseEventFaersCard`; BioData `FaersSeriousness`, `ReportDate`, `FaersPatient` and `FaersReporter` inside | Local copies | `adverse_event/response/rows.rs`: `AdverseEventDrug` (about 25 fields copied from BioData `FaersDrug` under other names), `AdverseEventReaction`, `AdverseEventIdentityCounts`, `AdverseEventUnmappedCode` |
| Adverse event (MAUDE) | Local `AdverseEventMaudeCard` | Local copies | `AdverseEventDevice` (copies BioData `MaudeDevice`), `AdverseEventNarrativeItem` (copies `MaudeNarrative`) |
| Adverse event (VAERS) | Local | Local | `adverse_event/vaers.rs`: `VaersRow`, `VaersNotice`, `VaersScope`, `VaersSummary`. No BioData type at all |
| Diagnostic | Local; only `WhoIvdRow` is BioData in the reply | Local | `response/diagnostic.rs`: `GtrHeader`, `GtrCard`, `GtrNativeStatus`, `GtrLabAddress`, `GtrLabCertification`, `DiagnosticLaboratory`, `DiagnosticPmaHeader`, `DiagnosticPmaCard`, `DiagnosticPmaRegulatory`, `DiagnosticClearance`; `device_recall.rs`: `DeviceRecallHeader`, `DeviceRecallCard`; `diagnostic_companion.rs`: 4 types; `gtr_relations.rs`: 3 types. BioData already has `GtrTestVersion` and `DeviceSubmission`; the adapters fill them and then copy them into these |
| Cell line | Local `CellLineHeader` over BioData `CellLineXref`, `CellLineName`, `CellLineVariation` | BioData | `cell_line/response.rs`: `CellLineChemblRecord`, `CellLineRelease` |
| Study (cBioPortal) | BioData `Study`, `StudyProfile`, `StudySampleList`, `StudyFile` | Rows local | `study/response.rs`: `StudyMutation`, `StudySample`, `StudyCopyNumber`; `structural_variants.rs`: `StudyStructuralVariant` |
| GWAS | Local; BioData supplies only IDs and the p-value | Local | `response/variant_population.rs`: `GwasAssociation`, `GwasEffectAllele`, `GwasCatalogAllele`, `GwasTrait`; `gwas/response.rs`: `GwasStudy`, `GwasStudySample`, `GwasLocus`, `GwasReportedGene`, `GwasAncestry`, `GwasCountry` |
| PGx | BioData (21 types) | BioData | `pgx/response.rs`: headers and page wrappers only. In good shape |
| Biomarker, organization, grant | Local | Local | `response/biomarker.rs`: `BiomarkerHeader`, `BiomarkerCard`; `organization.rs`: `Organization`, `OrganizationCoordinates`; `grant.rs`: `Grant`, `GrantInstitute`, `GrantOrganization`, `GrantInvestigator` |

Families whose content is essentially all BioData: PGx, phenotype, pathway, protein, author, cell line, disease (after 1396), article header and card (after 1396). Families that are mostly or wholly one-off core structs: gene sections, GWAS, diagnostics, drug regulatory sections, trial results, NCI trial sections, adverse-event rows, VAERS, grants, organizations, biomarkers.

### What moved and what did not

Evidence, each reproducible with one command:

- **The move list.** BioData's own inventory (`sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md` in the BioData repository at the pin) lists 80 content types to move, 10 wrappers to keep and 16 vocabularies. I could match 73 of the 80 rows by name. All 73 are still declared in core at the release candidate, at the same paths. All 10 wrappers are also still there, which is as designed.
- **The count.** `git grep -cE '^\s*pub (struct|enum) ' REV -- crates/biomcp-types crates/biomcp-adapters` gives 856 at `d1dae0d41` (the December 3 review's candidate) and 858 at HEAD. The move list counted 580 on November 1.
- **What left core between December 3 and now:** six content types (`AbstractPart`, `MeshHeading`, `MeshQualifier`, `DiseaseConcept`, `Correction`, `AdverseEventSeriousness`), plus two label-choice helpers removed for another reason. Ten new types arrived, mostly for drug-name resolution.
- **What BioData gained (0027 to 0031):** 425 published schemas with TypeScript types (0027); a trial record keyed by any registry (0028); renamed FAERS and MAUDE records (0029); `Disease`, `DiseaseConcept`, `Article`, `ArticleCitation` and MeSH values (0030); a description on every field (0031).
- **What core gained (1393 to 1396, 1401):** ClinicalTrials.gov and NCI trials build a BioData `TrialProtocol` first; FAERS and MAUDE adapters build BioData reports first; disease and article cards wrap the BioData records; every adapter has a checked list of fields it does not carry (`crates/biomcp-adapters/tests/dropped_fields/`, one list per source, about 80 files); eight public conversion functions exist for four families (`crates/biodata-convert-example/src/main.rs:17-24`).
- **What nobody has ticketed:** the rest of the list. BioData idea 0016 ("Move the 80 content types and 16 vocabularies") is still open with the trigger "When Ian restarts BioData work", which happened on December 3. Core has no ticket or idea file for it; `grep -rl neutral-types-left sdlc` finds only the December 3 review record. That review said so directly (finding 4: "Closing just those tickets leaves earlier families unaccounted for").
- **106 of BioData's 367 public types are never named in core source.** Most are parsing internals and the second consumer's types, but `DrugProduct`, `CellLineIdentity` and `DiagnosticRecord` are records core has a local parallel for.

### The decision against Ian's sentence

- **What the December 3 decision says** (`sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`): "Moving BioMCP's domain types into BioData, mapping each source into BioData values first, naming fields in BioData's own words, and recording what each adapter drops are part of BioMCP 1.0". It then says the lab's weighed findings "set the scope" and names two exclusions (no shared trial status, no HGNC change to `Gene`).
- **What the PM built from it:** four families and the dropped-field lists. The weighing it cites had ruled the full move "does not block 1.0" and proposed only bookkeeping for it, so the tickets followed the weighing, not the decision's first bullet.
- **What Ian asks for now:** "there's a bio data structure that's complete. There's no ancillary one-off data models that are not part of the biodata model ecosystem."
- **The gap, plainly:** the decision's first bullet and Ian's sentence both describe the whole move. The work done covers roughly 6 of 80 listed types plus the top-level record of four families. On my reading of the table above, somewhere over 150 user-facing content structs remain one-off models in core, across about a dozen families. "Recording what each adapter drops" is done for every source. "Mapping each source into BioData values first" is done for 8 of 78 sources as a callable conversion.

A second point Ian should know: core's plan (`sdlc/plan.md`, "After 1.0") quotes BioData's October 30 ruling that "BioData types only the small values ... Record shapes ... live in BioMCP". That ruling was about clinical (FHIR and OMOP) records, but it sits unqualified beside the December 3 decision and an agent can read it as permission to keep record shapes in core.

### Finding 1. Most user-facing content models are one-off structs in core (BLOCKS 1.0 as Ian states the bar)

Proposed ticket: **"Finish the BioData move, or record that 1.0 ships without it."** What is wrong: every entry of BioData's move list that could be checked (73 of 73) is still declared in `crates/biomcp-types` or `crates/biomcp-adapters`, families added since (trial results, cohort rows, Orphanet prevalence, ClinGen actionability, Purple Book, VAERS, grants) were never listed, and no ticket in either repository covers any of it. Where: the table above; BioData idea 0016; core `sdlc/plan.md`. Fixed when: either (a) Ian records that 1.0 ships with the listed families outstanding, the README, roadmap and docs site say so, and idea 0016 becomes ordered tickets for 1.1; or (b) one ticket per family lands, each removing the local structs, with a check that fails when a struct holding content is added to `biomcp-types` without an entry on an allow list of wrappers. A reviewer checks by rerunning the two counts above and seeing the move list's "still in core" column empty or explicitly accepted. Suggested order if (b): diagnostics and adverse-event rows first (BioData already has the records; core only needs to stop copying them), then GWAS, gene sections, drug regulatory records, NCI sections, trial results.

### Finding 2. Three completed tickets overstate what landed (SHOULD FIX BEFORE 1.0)

- **1393** says "NCI trials stop using a separate BioMCP type with NCI field names." `crates/biomcp-types/src/response/nci_trial.rs:1` still opens "NCI source fields keep their native names and vocabulary", and `NciDisease`, `NciDiseaseRef`, `NciTrialBiomarker`, `NciOutcome`, `NciArm`, `NciIntervention`, `NciCriterion` and `NciEligibilityStructured` remain, with fields such as `nci_thesaurus_concept_id`, `inclusion_indicator` and `is_lead_disease` (`nci_trial.rs:27-53`, `nci_detail.rs:48-145`). Only the top-level protocol became BioData's.
- **1394** says the adapters "fill BioData's renamed records; the six `*_label` wrapper fields go away where BioData's typed seriousness makes them redundant." Seven `_label` fields remain (`adverse_event/response.rs:43`, `response/rows.rs:12,15,35,77,143,170`), and the drug, device and narrative rows are still local copies of BioData's records under different names (`rows.rs`, built in `crates/biomcp-query/src/adverse_event_maude/rows.rs:4`). I did not check which labels BioData's typed seriousness makes redundant; `serious_label` beside a typed `seriousness` looks like one.
- **1396** says "BioMCP's own disease and article content types are removed." `DiseaseSite`, `OrphanetPrevalence`, `OrphanetEpidemiology`, `Tldr`, `Indexing`, `ArticleKey` and the supplement and evidence types remain.

Proposed ticket: **"Make 1393, 1394 and 1396 true or correct their records."** What is wrong: the ticket files say outcomes the code does not show. Where: the lines above. Fixed when: each named struct is gone or wraps the BioData record, or each ticket file states exactly what was left and points to the follow-up from finding 1.

## 3. JSON and schemas

In good shape, with two loose ends.

- **How JSON is produced.** Every command reply is a typed `Envelope<T>` (`crates/biomcp-types/src/response/envelope.rs:26-62`) serialized with serde; the body type fixes the schema ID through `ResponseBody::SCHEMA`. The reply and command registries are single macros (`reply_types!`, over 110 reply bodies; `command_types!`, 63 command rows in `crates/biomcp-types/src/query/commands.rs`).
- **Generated, not hand-written.** The 329 files in `crates/biomcp-types/schemas/` are produced by schemars from the Rust types. The test `checked_in_schemas_match_types` (`crates/biomcp-types/tests/schemas.rs:246-292`) fails on any difference; `make schema-generate` rewrites them. They are compiled into the binary (`crates/biomcp/build.rs:17-45`) and served by `biomcp schema`.
- **Output is checked against them.** The case runner validates every reply against the schema its own `schema` field names before any assertion (`crates/biomcp/tests/runner/schema.rs:131-150`), across 1,310 YAML cases through both the CLI and MCP. Typed MCP tool inputs and output shapes are validated in `typed_dispatch.rs`, `typed_output_schemas.rs` and `protocol_schemas.rs`.
- **Coverage.** Every schema file is named by a registry entry, and every command row names a request schema. Local commands (health, help, keys, store, saved, sync, schema catalog) have reply types too. Not covered: `--format markdown` output and `biomcp skill` text, which are prose by design.
- **Limits of the check.** Reply schemas are deliberately open (`tests/schemas/generation.rs:35-37` strips `additionalProperties: false`), so an unexpected extra field cannot fail validation. 267 fields override their schema with `schema_with` or `schemars(with ...)` and 19 types implement `JsonSchema` by hand, so for those the schema is a hand statement about the serde output; the per-reply validation is what keeps them honest. MCP tools advertise only the first two levels of each reply shape (`crates/biomcp/src/mcp/output_shape.rs:1`), which is a size choice.

### Finding 3. One schema ID, two documents (SHOULD FIX BEFORE 1.0)

BioData now publishes 425 schemas under `biodata.*` IDs. Core still generates and ships its own copy of 83 of them (`crates/biomcp-types/tests/schemas/registry.rs:4-35` and siblings). The IDs match BioData's `schemas/ids.json` exactly, but 40 of the 83 documents differ: core's reply post-processing renames definitions to `Reply_*`, replaces closed enums with `x-extensible-enum` and drops `additionalProperties`. After undoing those three changes only an `x-enum-open` marker differs, so they describe the same data. But `biomcp schema biodata.allele/3` and BioData's `schemas/biodata.allele-3.schema.json` are different files under one versioned public name, and the docs site's BioData section (ticket 1400) is generated from BioData's copy.

Proposed ticket: **"One document per `biodata.*` schema ID."** What is wrong: two repositories publish different JSON under the same ID. Where: `crates/biomcp-types/schemas/` (83 files with `biodata.` IDs) against BioData `schemas/`. Fixed when: core either embeds BioData's published files unchanged, or publishes its reply-flavoured copies under a `biomcp.` ID; a test compares any `biodata.*` document core serves with the pinned BioData file byte for byte.

### Finding 4. The schema release baseline is five weeks old (SHOULD FIX BEFORE 1.0)

`release/schema-baseline.json` records 298 schemas at commit `454fa3e26` of 2026-11-05, status "release-candidate"; the tree has 329 and is 1,471 commits on. The landing gate and the full suite both compare against it (`scripts/landing_gate.py:26,31`). `release/qualification.md:52` says the release comparison "does not update the baseline". I found no step that resets it at the tag. If it is not reset, the first change after 1.0 is compared with a November snapshot that lacks 31 schemas, so those have no compatibility protection, and the 52 recorded review exceptions in `release/schema-reviews.json` carry forward. Separately, 1.0 will publish IDs such as `biomcp.request/32`, `biomcp.trial-page/18` and `biomcp.variant-page/17`: versions climbed against an unreleased baseline although Ian ruled there is no backwards compatibility before 1.0. That is cosmetic, and resetting versions would be churn; I only note it.

Proposed ticket: **"Reset the schema baseline at the 1.0 tag."** What is wrong: the comparison base predates 31 schemas and nothing replaces it at release. Where: `release/schema-baseline.json`, `release/schema-baseline.tar.gz`, `release/schema-reviews.json`, `release/qualification.md`. Fixed when: the qualification steps include regenerating the baseline from the tagged commit and emptying the review list, and the baseline's `source_commit` is the tag.

## 4. CLI and MCP parity

In good shape: one definition. The default MCP tool `biomcp` takes the CLI argument list. The entity tools (`crates/biomcp/src/mcp/typed.rs:186-355`) validate the action's object against the same command schema the grammar uses, spell a CLI argument list (`arguments::cli`), and run it through the same path. `search` and `fetch` are projections of the same commands. The only second list is the entity-tool map (`crates/biomcp/typed_front_map.rs`, 371 lines), which assigns each command to a tool and action; A script found 47 of the 59 distinct command paths in it directly and I confirmed six of the other twelve by hand (they are written across several lines); the build script also fails on a command with no source coverage (`crates/biomcp/build/front_map.rs:52-55`). The 2026-12-08 review ran the CLI and both MCP styles in pairs and found no reply differences.

## 5. Maintainability

Counts at `cc7514d4c`:

| Item | Count |
|---|---|
| Rust files / lines in `crates/` | 1,977 / 318,894 (about 214,000 in `src`, the rest tests) |
| Source files over the 600-line limit (300 for adapters) | 0 |
| Non-adapter source files at 570 to 600 lines | 20, two at exactly 600 (`biomcp-types/src/query/variant.rs`, `query/article.rs`) |
| Adapter files at 270 to 300 lines | 27 |
| Test files at 599 lines | 5 |
| Functions of 70 or more raw lines (my line count, not clippy's) | about 283; about 51 over 80 raw lines |
| `#[allow(...)]` | 0 (forbidden by a ratchet) |
| `#[expect(...)]` in source | about 100: 69 interior state, 28 environment or thread access, each with a reason and a listed location |
| `#[ignore]` tests | 3, each run by a named make target |
| TODO, FIXME, HACK, XXX | 0 |
| `unwrap`, `expect`, `panic!`, `unreachable!` outside test code | 9: 4 compile-time constant checks (`biomcp-adapters/src/monarch/mod.rs:162-174`), 1 constant `unwrap`, 1 constant-text `expect` (`biomcp-types/src/source.rs:256`), 3 in an opt-in load benchmark, 1 `unreachable!` over a fixed array (`biomcp-query/src/protein/sections.rs:107`). None is reachable from source data |
| Advisory exceptions in `deny.toml` | 0 |
| Licence exceptions in `deny.toml` | 18, each pinned to an exact version |
| Git dependencies | 1 (BioData, exact commit) |
| Exact-version (`=`) pins in manifests | 22 |
| Known-disagreement allow list for the live sweep (`tests/same-question-known.json`) | empty |
| Unit-test placement allow list (`tests/ratchets/placement_allowlist.rs`) | 572 lines |
| Adapter silent-drop ceilings (`tests/ratchets/adapter_value_ceilings.txt`) | 218 lines |
| Secret-scan ignore entries (`release/secrets.ignore.jsonl`) | 379 |
| Weekly census floors that are zero | 62 of 430 (already recorded in the December 8 review) |
| Python gate and release scripts | about 21,000 lines; Makefile 352 lines, about 60 targets |

Lint hygiene and dependency hygiene are in good shape. The risks:

### Finding 6. The limits are met by sitting on them (AFTER 1.0)

Twenty source files within 30 lines of the limit and five test files at 599 mean the next edit to any of them forces a split unrelated to the change. The repository answers this with more, smaller files: 1,469 source files averaging 146 lines. The drug query module is the clearest case: `crates/biomcp-query/src/drug/` is 76 files and 14,472 lines (a quarter of the query crate), holds eight separately named name-handling modules (`aliases`, `alias_lookup`, `name_evidence`, `name_fit`, `name_gather`, `name_pages`, `resolver`, `search_names`, `widen`), and took 37 of the 197 commits that touched `crates/` since December 1. It is also where the December 8 review's wrong answers clustered. Whether any function breaks the 80-line clippy limit can only be learned from running clippy.

Proposed ticket: **"Give the drug name path one owner module and headroom."** What is wrong: name resolution is spread over nine modules and many files sit at the size limit. Where: `crates/biomcp-query/src/drug/`; the 20 files listed by `wc -l` at 570 or more lines. Fixed when: one module owns resolving a typed drug name to a record and its search names, the others call it, and no source file is within 5 percent of its limit.

### Finding 7. Small stale items (AFTER 1.0)

- `crates/biomcp/tests/ratchets/dependencies.rs:44-81` allows `thiserror` for the adapters and query crates; neither manifest depends on it.
- `sdlc/planning/architecture.md` section 4 still describes the October split ("`biomcp-types` owns BioMCP requests and replies") and does not mention the December 3 ruling or what content remains in core. `ROADMAP.md` ticks "Biodata types and schema" for every entity.
- `crates/biomcp-query/src/store/saved/store.rs:166` still creates `saved.sqlite` with default permissions while the cache is created owner-only (`crates/biomcp-fetch/src/cache.rs:110,384`). The December 8 review listed it as after launch; it is unchanged.
- `crates/biomcp/src/retired/` is 1,011 lines of guidance for 0.9 command spellings. It is not compatibility code, but it is a cost with an expiry date.
- Public conversion functions cover 8 of 78 sources, by ticket 1401's own scope.

Proposed ticket: **"Post-release tidy: stale allow entries, architecture page, saved-file permissions, retire the 0.9 guidance."** Fixed when each bullet above is gone or dated.

### Build and gate scripts

Nothing fragile that the December 8 review did not already raise and tickets 1415 and 1418 did not close (interop now runs in the full suite; the schema comparison runs when HEAD is main). The gate is large (about 21,000 lines of Python with its own tests), and the landing gate skips work by looking at which paths changed (`scripts/schema_release.py:27-52`, `changed-tool-proofs`), which is the kind of shortcut that has let a failure through before; the full suite does not skip.

## 6. Bugs shown by reading

I found no wrong-status, mislabelled-source or lost-error bug in the paths I read. Paging loops are carefully guarded: MyVariant stops at 10,000 rows and rejects an empty page (`myvariant/mod.rs:112-118`); OLS, Complex Portal and ClinicalTrials.gov reject a total that changes between pages or a repeated page token; Drugs@FDA stops on an empty page. One item:

### Finding 5. `search trial --site-count` has no cap on the trials it reads (AFTER 1.0)

`crates/biomcp-adapters/src/ctgov/site_count.rs:106-141` reads every trial that matches, 1,000 per page with all facility fields, until the registry returns no next page. Nothing refuses a broad search first (`site_count`, lines 69-84). A search such as a common condition with tens of thousands of trials makes dozens of sequential large requests; the only bound is the request deadline, and when it fires the reply is `failed`, not a partial count. The final check also requires the count read to equal the registry's total (lines 137-139), so a registry update during a long read fails the whole command. On the hosted service one caller can hold a worker for the full deadline this way. I could not run it, so the deadline's length and the real time are unmeasured.

Proposed ticket: **"Bound site counting."** What is wrong: an unbounded sequential read behind one flag. Where: `crates/biomcp-adapters/src/ctgov/site_count.rs`. Fixed when: a first request reads the matched total and the command refuses, with a usage message naming the limit, above a configurable number of trials; a case covers the refusal.

## What I could not determine

- Anything that needs a build: whether the gates pass at this commit, exact clippy function lengths, and whether the checked-in schemas match the types today (the test exists; I did not run it).
- Seven of the 80 move-list rows did not match my name pattern; I checked 73.
- Which of the seven `_label` fields BioData's typed values make redundant.
- Whether the release procedure resets the schema baseline somewhere outside `release/qualification.md`.
- Live behaviour of any command, including the site-count timing.
- The exact number of local content structs. The table lists them by file; "over 150" is my count of the names in it, including the ones abbreviated as "+N".
