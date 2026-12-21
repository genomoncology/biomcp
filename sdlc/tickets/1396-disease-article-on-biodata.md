# 1396 — disease-article-on-biodata

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: 184a05e090673ec8c48ac4639fe3fc7cbcc50983
Completed by: 1448 (family F) and 1463 (family N) moved the disease and article sections to BioData, 1493 (C5) the last article fields, and 1494 removed the guard's last pending lists.

Milestone: 10

## Outcome

BioMCP's disease and article replies are built from BioData's disease and article records (BioData 0030); the adapters map source to BioData first. BioMCP's own disease and article content types are removed.

## Why

Review finding 1 (lab-business-strategy `analysis/biodata-review-2026-12/review.md` and `weighing.md`). Ruling: `sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`.

## Proof

- Proof: the full case suite passes with BioMCP pinned to BioData main including 0030.
- Proof: the repo's handoff check through `pm job` on the handed-off revision.

## Changes

- Changes: as the outcome names.
