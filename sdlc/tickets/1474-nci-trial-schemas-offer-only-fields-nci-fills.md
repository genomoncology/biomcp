# 1474 — NCI trial schemas offer only fields NCI fills

Status: COMPLETE.
Landed: 198c020cbf44e243406a7646631fe0b1ad069f20

## Outcome

NCI trial replies' schemas and help list only fields NCI fills. Sponsor, start, primary completion, completion, study type, updated and update qualifier are either filled from NCI's reply or no longer offered for NCI rows.

## Why

Review of 1460 (2026-12-11): on main, NCI's schemas already list those seven fields though NCI never fills them on any command. Help and schemas must not offer unfilled fields (wave 1 lesson 7).

## Starts from

- Starts from: the NCI schema hook from 1460 that hides ClinicalTrials.gov-only fields; NCI's saved replies under tests/replies for which of the seven NCI actually carries; `help search trial` and `help get trial`.

## Keeps

- Keeps: every field NCI does fill; ClinicalTrials.gov rows unchanged; reply values unchanged.

## Proof

- Proof: for each of the seven, either a case showing it filled from a saved NCI reply or the NCI schema and help no longer listing it; regenerated schemas and site pages; the fast check.

## Report

- **Filled from NCI's reply (3 of 7).** NCI's trial record (`/api/v2/trials/{id}`, the saved get reply for NCT05136196) states `start_date` with `start_date_type_code`, `completion_date` with `completion_date_type_code`, and `study_protocol_type`. `get trial --source nci` now fills `start`, `completion` and `study_type` from them. ACTUAL is a listed date qualifier; NCI's ANTICIPATED is kept as published in `unlisted_kind`, with no translation to ESTIMATED. Search requests only its row fields, so these join `NciTrial::GET_ONLY`: `help search trial` leaves them out of NCI's list and their schema descriptions say they fill only on `get trial`.
- **No longer offered (4 of 7).** NCI's record has no primary completion date and no last-update date or qualifier, so `primary_completion`, `updated` and `updated_kind` leave both NCI schemas. It has no sponsor: `lead_org` is the lead organization, a different role (for NCT05136196 NCI's `lead_org` is SWOG, while ClinicalTrials.gov names the National Cancer Institute as lead sponsor), so `sponsor` leaves too.
- **Also unfilled, also removed.** NCI cards never fill `brief_summary`, `conditions` or `interventions` (the card carries them as `summary`, `diseases` and the arms section), so they leave both NCI schemas and help, per the Outcome. `summary` is filled only on `get trial`, so it joins `GET_ONLY` and leaves NCI's search help list.
- **Shape.** `biomcp.nci-trial-page/16`, `biomcp.nci-trial-cards/14`; schemas and site reference pages regenerated. NCI's snapshot namespace moves to `nci-trial/4` so continuations never read a card stored without the new fields. The dropped-field inventory loses the five NCI paths now read. ClinicalTrials.gov rows and existing NCI values are unchanged.
- **Proof.** `tests/cases/trial/nci-filled-fields.yaml` (the get card's start, completion and study type from the saved reply; red on main, job m5:669), `tests/cases/trial/nci-unfilled-fields.yaml` (both NCI schemas omit the seven unfilled names) and `trial/fields-by-source` (NCI's exact search help field list, which no longer starts with `brief_summary`). `trial/nci-get`'s summary-section ceiling rises to its measured 4191 bytes, as 1460 did, because the card now carries the three filled fields.