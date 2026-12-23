# 1663 — Trait search for diabetes suggests type 2 diabetes

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: B, because a person who searches for a common disease name is pointed to rare traits, and our reply to them promised a later fix.
Reported by: [public issue 296](https://github.com/genomoncology/biomcp/issues/296), which names `--trait diabetes` as returning nothing. Retested on the published 1.0.1, December 23, 2026.
Files: crates/biomcp-adapters/src/gwas/search/traits.rs, crates/biomcp-query/src/gwas/traits.rs, tests/cases/gwas/trait-empty.yaml, tests/cases/gwas/trait-common-word.yaml, release/notes.md

## Outcome

`search gwas --trait diabetes` names every GWAS Catalog trait whose label holds the word, so type 2 diabetes mellitus (MONDO_0005148) is among them.

## Cause

`trait_matches` reads the first 10 matches, sorts them by the length of the name and keeps three. The catalog has 18 matches for "diabetes", and type 2 diabetes mellitus is the 16th. Reading all 18 isn't enough: four shorter names would still fill the three places.

## Decisions

- **List them all, rank nothing.** Read one page of 50 matches. The notice names each one with its ID, shortest name first, as now. We don't rank by popularity, because BioMCP [doesn't guess what someone means](../decisions/does-biomcp-guess-meaning-from-text.md).
- **Over 25 matches,** the notice names the first 25 and says how many there are in all.
- `next` keeps offering three searches, in the same order as the notice.
- No word gets special treatment. "Hypertension" (19 matches) and "diabetes" follow the same rule.

## Proof

- A new case from a recorded reply: `--trait diabetes` names all 18 traits, MONDO_0005148 among them.
- A case with more than 25 matches names 25 and gives the total.
- `--trait "type 2 diabetes"` still lists type 2 diabetes mellitus first, and its first `next` still searches MONDO_0005148.
