# 1277 — icite-null-citing-list-empty

Status: WITHDRAWN. superseded by 1287

Milestone: 10

## Outcome

`article citations <PMID>` reads iCite's null citing list as an empty list (`complete`, 0) and a PMID iCite does not hold as `absent`, never `failed` `bad-reply` with a `--fresh` step.

## Why

Finding F12 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md): an uncited paper fails, and the article card offers that call.

## Evidence

- `biomcp article citations 30010954`: `failed`, `bad-reply`, exit 4, a `--fresh` step; `get article 30010954 --section citations` shows `cited_by: 0`, `complete`, and offers `article citations 30010954` (j50379).
- iCite writes a null citing list for an uncited paper; 35 of 175 sampled PMIDs it holds were uncited.

## Proof

- Proof: Outside-in cases on recorded replies: an uncited PMID returns `complete`, 0; a PMID iCite lacks returns `absent`.

## Starts from

- Starts from: The iCite adapter (`crates/biomcp-adapters/src/icite/`).

## Keeps

- Keeps: Cited papers.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/icite/`, article cases.
