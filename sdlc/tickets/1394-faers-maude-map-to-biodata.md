# 1394 — faers-maude-map-to-biodata

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: 1f558c27f1ec373bc89f4654aa58eb50b45a8e28
Completed by: 1443 (family A) made FAERS, MAUDE and VAERS rows BioData records and removed the `_label` fields, and 1494 removed the guard's last pending lists.

Milestone: 10

## Outcome

BioMCP follows BioData 0029: FAERS and MAUDE adapters fill BioData's renamed records; the six `*_label` wrapper fields go away where BioData's typed seriousness makes them redundant; replies and schemas change accordingly. Start from experiment item 6 (two FAERS replay cases failed there: code-words and seriousness).

## Why

Review finding 2 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`). Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: the full case suite passes with BioMCP pinned to BioData main including 0029.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
