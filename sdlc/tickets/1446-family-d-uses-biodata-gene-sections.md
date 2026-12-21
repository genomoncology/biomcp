# 1446 — Family D uses BioData: gene sections

Status: COMPLETE.
Landed: 1350d0bab2c5f983a10a74e9788357962bf76700

## Outcome

Every content type of this family (gene sections) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family D of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: ClinGen, GenCC, constraint, expression, OncoKB gene, CIViC gene and withdrawn-gene content are BioData records. BioData half (M): new `gene::annotations`; validity and GenCC records extend `DiseaseAssociation` as the move list says. Core half (M): `response/gene/*.rs`, `response/gene_discovery.rs`, `response/disease_validity.rs` (it embeds the validity and GenCC types); adapters `clingen`, `gencc`, `gnomad` constraint, `hpa`, `oncokb` gene, `civic` gene, `hgnc`. JSON: unchanged. Collides with: C on `crates/biomcp-adapters/src/gnomad/` (different files: `mod.rs` constraint against `variant.rs`); F on nothing if F leaves `disease_validity.rs` to D.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family D paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0036

## PM decision

2026-12-10, on the developer's questions: `GeneHeader` stays a wrapper and does not hold the whole `biodata::Gene`. Gene search rows are a cost every search pays (`tests/cases/gene/search.yaml` caps each row at 60 tokens), and the plan promises unchanged JSON here. Five of its six fields are already BioData types (`HgncId`, `GeneSymbol`, `LocusGroup`, `GeneLocation`, `GeneStatus`) and `match` is a wrapper, so `name` takes one field exception, which the PM judged smaller and more honest than a new BioData record that would duplicate `Gene`. `DiseaseCurationGene` stays a wrapper: both its fields are BioData types (`HgncId`, `GeneSymbol`), and `SourceGeneRef` would rename them. `ClinGenGene` and `ClinGenActionability` stay wrappers with their content moved.

## Changes

- Moved to BioData and re-exported from `biomcp-types` under the same names: `ClinGenValidity`, `ClinGenGeneDosage`, `ClinGenActionabilityRow`, `ClinGenActionabilityPair`, `ClinGenRegion`, `ClinGenRegionDosage`, `GenccSubmission`, `Constraint`, `GeneExpression`, `TissueNtpm`, `CancerPtpm`, `RnaAbundance`, `RnaUnit`, `Oncokb`, `OncokbCard`, `OncokbTranscript`, `OncokbGeneType`, `CivicGene`, `WithdrawnGene`. The adapter's `clingen::Dosage` became BioData's `ClinGenDosage`.
- Kept as wrappers in `wrappers.txt`, each with a kind and a reason: `ClinGenGene` (the three read outcomes beside BioData validity, dosage and evidence; the dosage row is flattened, so the reply keeps `haploinsufficiency`, `triplosensitivity` and `dosage_date`), `ClinGenActionability` (two read results and `report_index`, a fixed link BioMCP adds, excused as a field), `GeneHeader` (five BioData gene values, the name under a field exception, and the match) and `DiseaseCurationGene`.
- The guard's field exceptions recorded unjudged for this family moved to `wrappers.txt` with reasons: the ClinVar gene counts (decision 8: counts BioMCP computes from its own searches, plus the einfo build and the search term), `DiseaseCurationCoverage.export_rows` and `.matched` (counts over BioMCP's local copy), and `RegionFind`'s variants (the caller's band, ID or interval).
- Public conversion: `hpa::to_expression`, with an arm in `biodata-convert-example` and a saved-reply test. The HPA module now builds without the fetch feature.