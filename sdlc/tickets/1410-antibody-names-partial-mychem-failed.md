# 1410 — antibody-names-partial-mychem-failed

Status: COMPLETE.
Landed: 3c808548ad55eaa9bbe449585916eb74493b0899

Milestone: 10

## Outcome

`get drug trastuzumab`, `nivolumab`, `Herceptin` and `Opdivo` return a complete reply, or a partial one whose reason names a real, current source fault. Find out first which it is: a MyChem outage or limit, or BioMCP asking MyChem for these records in a way that fails (antibodies have no InChIKey, and 1405 changed how records are fetched for ChEMBL IDs).

## Why

The 1409 comparison (2026-12-07, 380 names, two live runs) found 22 names, mostly antibodies, that come back partial on main with the MyChem source failed and the ChEMBL record opened instead. These are among the most asked-about cancer drugs.

## Proof

- Proof: the exact commands and replies for the 22 names from `sdlc/records/1409/drug-name-comparison.jsonl` on the 1409 branch, the MyChem request BioMCP sends for one of them and MyChem's answer to it, and a same-question or drug case from saved replies that fails before the fix. If the cause is the source and not BioMCP, the proof is the direct MyChem reply and a reason in BioMCP's reply that says so.

## Starts from

- Starts from: the MyChem adapter in `crates/biomcp-adapters/src/mychem/`, the drug name pages in `crates/biomcp-query/src/drug/name_pages/mychem.rs`, 1405's record fetch for ChEMBL IDs, and the comparison record on the 1409 branch.

## Keeps

- Keeps: small-molecule lookups, the reply byte ceilings, honest partial replies when MyChem really is down.

## Defers

- Defers: nothing.

## Changes

- Changes: the MyChem adapter or drug name pages, and one case with saved replies.
