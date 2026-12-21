# 1393 — trials-map-to-biodata

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: 6c275ff754378659c1c0e51a1ac8d9638a5f36cf
Completed by: 1447 (family E) moved NCI trial sections, biomarkers and organizations to BioData records, and 1494 removed the guard's last pending lists; the `Nci*` types left in core are listed wrappers that hold those records.

Milestone: 10

## Outcome

ClinicalTrials.gov and NCI adapters map into the BioData trial record (BioData 0028) first, then BioMCP wraps it in the reply; NCI trials stop using a separate BioMCP type with NCI field names. Each registry's own status and phase spellings are kept. Every existing trial case passes, with reply changes reviewed. Start from experiment branch `experiment/1391-biodata-hour` item 5 (two replay cases failed there: NCT02563002 and NCT04303780).

## Why

Review findings 3 and 4 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`). Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: the full case suite passes with BioMCP pinned to BioData main including 0028.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
