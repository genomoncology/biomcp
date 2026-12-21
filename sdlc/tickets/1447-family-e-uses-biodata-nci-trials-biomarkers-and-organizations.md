# 1447 — Family E uses BioData: NCI trials, biomarkers and organizations

Status: COMPLETE.
Landed: cde51d7acd0d46ca41d41e2045d5485a09fe1506

## Outcome

Every content type of this family (nci trial sections, biomarkers and organizations) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family E of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: no reply field is named in NCI's words and no `Nci*` content struct remains; NCI arms, outcomes and eligibility are BioData's `TrialArm`, `TrialOutcome`, `TrialEligibility`. BioData half (S): extend `trial_detail.rs` with the NCI-only values (disease with lead flag and inclusion indicator, biomarker, structured eligibility numbers, intervention concept, criterion order, matched site), an NCIt concept record for biomarkers, an organization record using `TrialCoordinates`, the NCI phase vocabulary. Core half (M): `response/nci_trial.rs`, `nci_detail.rs`, `nci_phase.rs`, `biomarker.rs`, `organization.rs`; adapter `nci`. JSON changes (decision 1): `nci_thesaurus_concept_id` becomes `ncit_id`, `inclusion_indicator` becomes `inclusion`, `is_lead_disease` becomes `lead`, `org_*` loses its prefix, NCI outcome `name`/`timeframe`/`type_code` become `measure`/`time_frame`/`kind` with the native code kept. This completes 1393's written outcome. Collides with: K on BioData's trial files (E owns `trial_detail.rs`; K adds a new `trial_results.rs`).

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family E paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0037

## Notes

- The NCI adapter builds BioData records (BioData ticket 0037): diseases are `TrialDisease`, card diseases `TrialDiseaseRef`, matched biomarkers `TrialBiomarker`, the matched site `TrialSiteSummary`, arms `TrialCodedArm`, interventions `TrialInterventionConcept`, outcomes `TrialCodedOutcome` (optional `kind` plus NCI's own code in `kind_code`), eligibility `TrialStructuredEligibility` (BioData's `TrialEligibility` plus NCI's numeric ages and `unlisted_sex`) and `TrialCriterion`, organizations `TrialOrganization` with `TrialCoordinates`, and biomarker concepts `BiomarkerConcept` and `BiomarkerConceptDetail`. The phase and status filters use BioData's `NciTrialPhase` and `NciTrialStatus`.
- Deleted from core: `NciDisease`, `NciDiseaseRef`, `NciMatchedSite`, `NciTrialBiomarker`, `NciArm`, `NciIntervention`, `NciOutcome`, `NciCriterion`, `NciEligibility`, `NciEligibilityStructured`, `NciTrialPhase`, `NciPhaseFilter`, `NciStatusFilter`, `BiomarkerHeader`, `BiomarkerCard`, `OrganizationCoordinates`. `Organization` stays as a wrapper that flattens `TrialOrganization` and adds BioMCP's `next` step; it is on the wrapper list.
- Field exceptions moved from the pending list to the wrapper list with their reasons: `Page.received`, `NciArmRecord` `arm_index` (both variants), `NciTextPage.total_characters`, `NciTrial.matching_sites`, and the two `attribution` notices are values BioMCP computes or writes. `Detail.summary` and `Trial.brief_summary` are gone: the summary section reads the protocol's `brief_summary`, so control characters in a summary now appear as BioData's visible escapes.
- Reply changes (decision 1): `nci_thesaurus_concept_id` is `ncit_id`, `inclusion_indicator` is `inclusion`, `is_lead_disease` is `lead`, `org_*` loses its prefix in organization rows and matched sites, organization coordinates are `latitude` and `longitude`, arms carry `label`, `kind`, `unlisted_kind` and `description`, outcomes carry `kind`, `measure`, `description`, `time_frame` and `kind_code`, and structured eligibility carries `minimum_age`, `maximum_age` (BioData's age bounds holding NCI's text), `sex`, `unlisted_sex`, `healthy_volunteers` and `minimum_age_number`, `maximum_age_number`, `minimum_age_in_years`, `maximum_age_in_years`. Biomarker replies are unchanged.
- A new or missing NCI value never drops a record or loses NCI's text (review of c7334b3). An outcome whose `type_code` is missing or not PRIMARY, SECONDARY or OTHER_PRE_SPECIFIED is kept without `kind`, with any code in `kind_code`; an arm type outside BioData's arm kinds is kept in `unlisted_kind`, and a sex outside ALL, FEMALE and MALE in `unlisted_sex`. The case `trial/nci-unlisted-codes` proves this on a synthetic reply and fails on c7334b3.
- Arm and outcome descriptions are NCI's plain text, as before this ticket, so `--format md` keeps the arm and outcome sections as tables; a Markdown description had turned each row into its own block.
- New public conversions: `nci::to_organizations` and `nci::to_biomarkers`, with `nci-organizations` and `nci-biomarkers` arms in the conversion example and saved-reply tests. The decoding they share moved out of the `fetch` feature.
- Snapshot namespaces rose to `nci-trial/3` and `biomcp.organization-snapshot/3` because the saved shapes changed.
- The NCI source page (`site/src/data/source-cautions.md` and the generated `nci.mdx`) names the new fields. Site examples are re-recorded after the last wave, as the plan says.