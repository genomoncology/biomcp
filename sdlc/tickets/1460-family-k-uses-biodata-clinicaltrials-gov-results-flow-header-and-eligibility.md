# 1460 — Family K uses BioData: clinicaltrials.gov results, flow, header and eligibility

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (clinicaltrials.gov results, flow, header and eligibility) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family K of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

BioData half (M): a new `trial_results.rs` with the 23 result and flow types moved as they are, and `TrialProtocol` gains `results_first_posted`, `enrollment`, `why_stopped`, `acronym`, `official_title`. Core half (L): `response/trial_results.rs`, `trial_flow.rs`, `trial_get.rs` (`TrialEligibilityPage` holds `TrialEligibility`), `trial_header.rs` (`TrialHeader` holds `TrialProtocol`); adapter `ctgov`. JSON: unchanged if the header flattens the protocol and keeps `nct_id` (decision 3); otherwise `nct_id` becomes `id`. L for volume and because `TrialHeader` is in ten files.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family K paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0043

## Report

- **Types moved (25 of 25).** The 22 result and flow types are BioData records now (biodata-public/0043, `trial_results.rs`); `biomcp-types` re-exports them under the same names and `response/trial_flow.rs` is gone. `TrialPostedCard` is a wrapper: BioData's `TrialProtocol` (schema 2), which now holds enrollment, the stop reason and the results-first-posted date, plus BioMCP's `more_ids` hint. `TrialHeader` holds BioData's new `TrialProtocolSummary` flattened, plus `nct_id`, the capped condition and intervention names and the matched arms. `TrialEligibilityPage` holds BioData's `TrialEligibility` flattened (its `criteria` is the page's fragment), plus BioMCP's split, paging and continuation fields. The adapter's `Detail` no longer carries its own enrollment, stop reason or results date.
- **Field exceptions.** The 19 field lines on the pending list are on `wrappers.txt` with reasons; each is BioMCP's criteria split, gene-mention match, count, cap, distance, paging, request or fixed attribution. `TrialHeader.conditions` and `.interventions` are BioMCP's cap of the first three names with the registry total; `get trial` keeps every name in `TrialProtocol`.
- **JSON.** Field names are unchanged; the protocol identity stays on `TrialProtocol`, outside the row summary, so a search row keeps `nct_id` as its only identity. A value outside the registry's published list is now kept as written instead of being dropped with a field problem: status, phase and study type as text, and BioData's `unlisted_kind` (enrollment, dates, arms, interventions), `updated_unlisted_kind` and `unlisted_sex`; synthetic cases `trial/unlisted-search-values` and `trial/get/unlisted-values` show each. The `get trial` card now fills the acronym, official title, primary purpose and has-results flag from the registry reply. Reply schemas: `biomcp.trial-cards/15`, `biomcp.trial-page/19`, `biomcp.trial-header/7`; NCI rows map the acronym, official title, primary purpose and stop reason (`why_study_stopped`) from NCI's trial reply on `get trial` (NCI search requests only its row fields, so search rows leave them empty), and the NCI reply schemas leave out the results flag, enrollment, results-posted date and update-date qualifier, which NCI's reply does not carry. Because NCI search rows never carry the four mapped fields, `help search trial` leaves them out of NCI's field list (`NciTrial::GET_ONLY`) and their NCI schema descriptions say they fill only on `get trial`. A search row's `primary_purpose` description says again that it fills only with `--arms-for`. The trial snapshot namespace moves to `trial-results/3` so old cached projections are refetched.
- **Reply sizes.** The filled card (official title, purpose, results flag) and NCI's four mapped fields make seven trial cases' replies larger, so their `max_bytes` rise to the measured sizes; `help search trial` keeps its old size and NCI field list. The dropped-field inventories lose the ClinicalTrials.gov and NCI fields the adapters now read.
- **Conversions.** `ctgov::to_trial` (existing) and new `ctgov::to_trial_results`, with a `ctgov-results` arm in `biodata-convert-example` and a saved-reply test.
- **Not done.** Search rows still fill `primary_purpose` only with `--arms-for`, as before.
- **Pin.** Throwaway BioData branch `pin/0043-k-on-dc43ff8`: core main's BioData commit (dc43ff8) plus only family K's BioData commits.