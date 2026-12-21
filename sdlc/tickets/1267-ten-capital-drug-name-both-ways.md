# 1267 — ten-capital-drug-name-both-ways

Status: COMPLETE.
Landed: 44cad931541539ef1fcf3d30f09061dd49cdb33b

Milestone: 10

## Outcome

`get drug` on an input that fits both the drug-name grammar and a source ID grammar is tried both ways, so upper-case names such as `NELARABINE`, `AVOBENZONE` and `PEMBROLIZUMAB` return the same record as their lower-case spelling; case is never folded.

## Why

Finding F4 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): "no source holds it" for a drug every source holds.

## Evidence

- `biomcp get drug NELARABINE`: `absent`, exit 1, all eight identity rows `not-found`; `nelarabine` and `Nelarabine` are `complete`. `AVOBENZONE` is `absent` while `search drug AVOBENZONE` lists it first (j50372).
- Cause 1 (weigher): `crates/biomcp-types/src/drug/source.rs`, `native_id`, treats any ten-character string of capitals and digits as a MyChem.info key, so the name is asked as an ID only. IMATINIB, OSIMERTINIB, METFORMIN, WARFARIN and TAMOXIFEN in capitals return `complete` (j50396).
- Cause 2, not yet found: `PEMBROLIZUMAB` (13 letters) in capitals is also `absent` (j50396). Find and fix it in this ticket.
- ChEMBL and FDA write preferred names in capitals, so agents copying names from other replies meet this. Ticket 1262 used NELARABINE as its witness without finding this cause; the weekly MyChem floors of 7 in 8 record these misses.
- PM decision (2026-11-30, owner ruling relayed by the coordinator): a census floor is raised to the measured level when a fix lands. After this lands, raise the MyChem classes' floors to the reach the census then measures, in this ticket.

## Proof

- Proof: Outside-in upper-case reach cases on recorded replies: NELARABINE, AVOBENZONE and PEMBROLIZUMAB return `complete` with the same record as lower case; a real ten-character MyChem key still resolves as an ID.
- Proof: One `make weekly-reach-census` through `pm job` after the fix, with the MyChem floors raised to its measured reach.

## Starts from

- Starts from: `crates/biomcp-types/src/drug/source.rs` (`native_id`), the drug identity path in `crates/biomcp-query/src/drug/`, `scripts/weekly_reach_floors.json`.

## Keeps

- Keeps: Lower- and mixed-case names; real MyChem keys; no case folding (no-text-heuristics decision).

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-types/src/drug/`, `crates/biomcp-query/src/drug/`, `scripts/weekly_reach_floors.json`, drug cases.
