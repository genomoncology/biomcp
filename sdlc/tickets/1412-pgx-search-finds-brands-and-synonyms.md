# 1412 — pgx-search-finds-brands-and-synonyms

Status: WITHDRAWN. superseded by 1420

Milestone: 10

## Outcome

`search pgx --drug Plavix`, `Coumadin`, `Jantoven` and `paracetamol` return the same pairs as `clopidogrel`, `warfarin` and `acetaminophen`, on both the CPIC and ClinPGx routes, whether or not MyChem answers. When no tried name finds a pair the reply says which names were tried; it is `partial` if the name lookup was unfinished.

## Why

Finding B2 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: a clinician asking about Plavix is told there is no pharmacogenomic guidance.

## Proof

- Proof: same-question cases from saved replies for Plavix/clopidogrel and Coumadin/warfarin on both routes, failing before the change; live runs agreeing.

## Starts from

- Starts from: `crates/biomcp-query/src/pgx/search.rs:30,62,157` (only the first four other names are tried, in list order; ClinPGx sends the typed name only), and the salt-stripped molecule name from `crates/biomcp-query/src/drug/name_gather.rs`.

## Keeps

- Keeps: results for generic names, 1404 refusal to trust junk synonyms and short codes, byte ceilings.

## Defers

- Defers: the wider "resolve names once" redesign, which the root-cause analysis decides.

## Changes

- Changes: `crates/biomcp-query/src/pgx/`, cases.
