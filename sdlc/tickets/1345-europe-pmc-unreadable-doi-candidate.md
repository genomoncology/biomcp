# 1345 — europe-pmc-unreadable-doi-candidate

Status: COMPLETE.
Landed: 534aa9a6b644a28cff18bd68ba50368687037229

Milestone: 10

## Outcome

After PubMed misses a DOI, an unreadable DOI on a Europe PMC candidate cannot establish that the paper is absent. Continue checking the returned candidates. If none proves an exact match and a malformed DOI prevents a decision, report the existing Europe PMC bad-reply outcome.

## Why

On main at 247986bef, pm job j52102 exercised the real CLI twice. A genuine zero-hit replay and a synthetic single hit with a valid source and ID but an object in its DOI field both returned exit 1, `absent`, and Europe PMC `ok`. Live frequency is unknown.

## Proof

- Proof: replay a PubMed miss and the malformed Europe PMC identity and assert the source failure at the CLI. A malformed candidate followed by a valid exact match resolves to the checked core article. The existing genuine zero-hit result stays absent.

## Starts from

- Starts from: `europepmc::by_doi` currently treats `Field::Invalid` as an empty optional value. The article fallback uses its `Ok(None)` to retain the PubMed miss.

## Keeps

- Keeps: legitimate missing optional fields, valid nonmatching DOIs, PubMed hits, result truncation safeguards, and verification of the core record's DOI. Use the existing request and error contracts.

## Changes

- Changes: `crates/biomcp-adapters/src/europepmc/doi.rs`, `tests/cases/article/get/`, `tests/replies/article/get/`.
