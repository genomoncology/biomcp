# 1260 — document-source-and-entity-design-process

Status: COMPLETE.
Landed: b07c68bb5a3889b04b901a58852fed9d0f1b74ce

Milestone: 10

## Outcome

`sdlc/planning/source-design.md`, linked from architecture section 3, gives the design process for adding or changing a source or designing an entity: one checklist step per census lesson and one for next steps, each with its source and the existing check that enforces it, or a plain statement that none exists.

## Why

No design process existed, and the CIViC benchmark pilot and the source reach census found routes designed from BioMCP's entities and bank questions outward instead of from the source's own record types inward ([source reach census](../records/2026-11-27-source-reach-census.md), Lessons 1 and 9).

## Evidence

- Sources: the census Lessons; the CIViC tickets 1202, 1203 and 1251 to 1255; 1258, whose MCP reply offered no call that loads the table; architecture sections 3, 4, 6 and 9; the offline reach check (1240, 1242) and the weekly census (1241).

## Proof

- Proof: `scripts/check_docs.py` and `scripts/test_docs.py` pass through `pm job` with the new link and section text; every check file the checklist names exists.

## Starts from

- Starts from: `sdlc/planning/architecture.md`, `sdlc/records/2026-11-27-source-reach-census.md`, the tickets above, `tests/cases/reach/`, `scripts/weekly_reach_census.py`, `crates/biomcp/tests/runner/`.

## Keeps

- Keeps: architecture rule tables and their checks unchanged; no new check invented.

## Defers

- Defers: a check for each step marked "No check"; 1255 owns the placeholder check and 1258 the MCP route for its case.

## Changes

- Changes: `sdlc/planning/source-design.md`, `sdlc/planning/architecture.md`, this ticket.
