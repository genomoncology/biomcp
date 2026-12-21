# 1457 — Family H uses BioData: clinvar and clingen variant assertions

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (clinvar and clingen variant assertions) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family H of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

BioData half (M): `variant::statement` gains the assertion record, detail, condition with database and accession, condition relationships, the evidence-repository document and assessments, record kind and domain vocabularies, the included-in relation. Core half (M): `response/variant_assertions.rs`; adapters `clinvar`, `erepo`. JSON: unchanged. Collides with: I on BioData's `variant/statement/` (H and I add separate files).

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family H paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0040

## Report

- Nine family H types are BioData records now (BioData ticket 0040), and the domain uses BioData's existing `ClassificationType` instead of a second vocabulary (review). The ClinVar and ClinGen Evidence Repository adapters build `biodata::VariantAssertion` rows with `AssertionDetail`, `AssertionCondition`, `AssertionConditionRelationship`, `AssertionDocument`, `AssertionAssessment`, `UnmappedAssertion` and `ClinvarIncluded`; the core copies are deleted.
- One wrapper stays: `VariantAssertion` in `response/variant_assertions.rs` holds the BioData row under `#[serde(flatten)]` plus two fields BioMCP computes: `matched`, set when a row is the RCV or SCV accession `variant get` asked for, and `outcome_conflicts` (review: moved out of BioData's `AssertionAssessment`), the positions in `detail.document.assessments` whose outcome wording contradicts its SEPIO identifier. The evidence-repository history read fills it. It keeps its name so the reply schemas keep `Reply_VariantAssertion`; inside the types crate the BioData row is always written `biodata::VariantAssertion`. Ratchet: wrapper line `section-holder` plus the field exceptions `VariantAssertion.matched` and `VariantAssertion.outcome_conflicts`.
- The two pending field lines `clinvar/search.rs::SearchPage.consumed` and `.excluded` move to the wrapper list with reasons: native positions BioMCP's paging used, and candidates BioMCP withheld. Both are BioMCP's own counts. The family's pending list is `max: 0`.
- Conversions: `clinvar::to_assertions(bytes)` reads a saved VCV archive and `erepo::to_assertions(bytes)` a saved evidence-repository summary page; both build with the adapters crate's `fetch` feature off, and `biodata-convert-example` has `clinvar` and `erepo` arms. A record the live read would refuse is a `ConvertError::Record`, never a row left out silently. Tests in `crates/biodata-convert-example/tests/saved_replies.rs` use the saved `domains` and `erepo-current` replies and synthetic replies with an unknown classification wording, which stays as the publisher wrote it.
- Classification types (review): a child of a ClinVar classification element that is not a listed type and not one of its known non-type children (`ReviewStatus`, `Citation`, `Comment`, `ExplanationOfClassification`, `ClassificationScore`, `NoClassification`, and `XRef`, added on review: ClinVar's VCV schema 2.0 to 2.6 allows it in a submitted classification, and without it a submission cross-reference was read as a new type and refused the record) is a type ClinVar added later. It becomes a row whose domain is ClinVar's element name, with its wording unmapped, and a `classification_type` problem for the record; it is never dropped and never read as no classification. The reviewer's two synthetic archives (only the new type; germline beside it) are conversion tests in `saved_replies.rs`. The problem is checked through the live read on a saved reply: `mapped_refusals` trial `variant-assertions/unlisted-clinvar-type-keeps-its-name-and-a-problem` renames the saved archive's oncogenicity element and expects a row with the new name, no `oncogenicity` row, the germline rows kept, and a `classification_type` problem for VCV000013961.
- JSON: the domain values are unchanged (`germline`, `somatic_clinical_impact`, `oncogenicity`, `unclassified`), now open. `matched` and `outcome_conflicts` print after the BioData fields; the per-assessment boolean `outcome_conflict` became the row's `outcome_conflicts` list. No saved reply or case holds `matched: true` or a conflicting outcome. Removing `outcome_conflict` from the assessment path is a breaking change, so the four replies that carry assertion rows move up one major version: `biomcp.variant-assertions/10`, `variant-card/17`, `variant-page/18` and `variant-population/15`; the cases that name them follow.
- Dropped-field lists: the `erepo` inventory passed unchanged in the live `mapped_refusals` test. The `clinvar` inventory there, which reads the search summary path this ticket does not touch, stalled on a live call and did not finish; it was not rerun.
- Pin: BioData `035f206` on the throwaway branch `pin/family-h-on-dc43ff8`, which is core main's pin `dc43ff8` plus only the family H commits of BioData ticket 0040, review fixes included (BioData main also holds records of families whose core halves have not landed). The lander gives the final commit.
- Site: the variant family rule in `site/scripts/gen-biodata.mjs` gains `assertion` and `unmapped-assertion`.
- Checks after review: one combined focused job on the final pin (fmt; schema and site regeneration, whose patch is committed; schema-release-check; types, conversion and adapter tests; both example arms; `cases variant/`; lint; docs check; site build). Its ratchet step found an inline test outside the listed locations and a counted conversion drop; both were fixed, and a second job then passed the full ratchets, the new `mapped_refusals` trial and adapter clippy. The fast check runs on the final tip.