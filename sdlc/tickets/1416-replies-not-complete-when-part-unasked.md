# 1416 — replies-not-complete-when-part-unasked

Status: COMPLETE.
Landed: 5a8bc9f891f81aece369931b6242b5ca2645e7be

Milestone: 10

## Outcome

Three cases stop saying `complete`: (1) a search widened by drug names is `partial` when the name source was disabled or skipped (`search drug Glucophage --source fda-drug-recall --disable-sources mychem`, `search adverse-event Keytruda` with MyChem down); (2) `search trial --condition "breast cancer" --exact-condition` retries in the registry case or carries a notice, never a silent 0; (3) a lookup of an ID that does not exist is `absent` with or without a section (`get variant clinvar:999999999 clinvar`).

## Why

Finding S1 and part of S4 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`.

## Proof

- Proof: cases from saved replies for each, failing before the change.

## Starts from

- Starts from: finding S1 (with file references), `crates/biomcp-adapters/src/ctgov/filters.rs:47`.

## Keeps

- Keeps: real outages still report `failed` or `partial` with the source named.

## Defers

- Defers: nothing.

## Changes

- Changes: status rules for widened searches, the ClinicalTrials.gov filter, the variant section read, cases.
