# 1333 — not-found-404-versus-missing-endpoint

Status: COMPLETE.
Landed: 56c1593a52da1d8b88aef005ee9d06bd5cd27672

Milestone: 10

Depends on: 1291

## Outcome

ClinPGx and cBioPortal read a 404 as "no matching rows" only when the reply body says so in the source's own no-match form; a 404 for a missing or moved endpoint reports `failed` with its cause, not `absent`.

## Why

The 1291 review (2026-11-30) found `collection()` in `crates/biomcp-adapters/src/clinpgx/read.rs` treats every ClinPGx 404 with NotFound as an empty result, so a missing endpoint would read `absent`; the fetch error does not carry the reply body to tell the two apart, and the cBioPortal adapter has the same pattern. ClinPGx's real no-match body is `{"status":"fail","data":{"errors":[{"message":"No results matching criteria."}]}}`.

## Proof

- Proof: outside-in cases on recorded replies: a ClinPGx no-match 404 with the source's body stays `absent`; a 404 with any other body (a missing endpoint) reports `failed`; the same pair for cBioPortal; both fail on the old code.

## Starts from

- Starts from: `crates/biomcp-adapters/src/clinpgx/read.rs` (`collection`), the cBioPortal adapter's equivalent, the fetch error type in `crates/biomcp-fetch/`.

## Keeps

- Keeps: real no-match replies stay `absent`; no text heuristic beyond the source's documented no-match structure.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-fetch/` (error carries the reply body or a parsed kind), ClinPGx and cBioPortal adapters, their cases.
