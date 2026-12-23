# 1663 — Trait search for diabetes suggests type 2 diabetes

Status: COMPLETE.
Landed: c6001b3c47ef0551d3fae3ce7bba6cf91e382555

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

## Where this stands

- **What changes:** a trait search that finds no associations reads 50 catalog matches instead of 10 and names all of them, or the first 25 and the total when more than 25 match. `next` still offers three.
- **What gets deleted:** the cut to three names in the adapter.
- **What proves it:** a new recorded case for "diabetes" (18 matches) and "carcinoma" (148 matches) that fails on main, and the existing "type 2 diabetes" case unchanged.

### Done

- Recorded and live, "diabetes" names all 18 traits, type 2 diabetes mellitus fifth. "Carcinoma" (148 matches) names 25 and gives the total.
- "Type 2 diabetes" gives the same three names in the same order.
- Live: "hypertension" names all 19. "Asthma" is itself a trait with 3,236 associations, so it returns them and never needs the list.
- The new case fails on main's code and passes with the fix. On main it stops at the exit code, 0 where 1 is right, and the reply it prints names only diabetes insipidus, prediabetes syndrome and family history of diabetes.

| Search | Reply before | Reply after |
|---|---|---|
| `--trait diabetes` | 909 bytes | 1,566 bytes |
| `--trait carcinoma` | 916 bytes | 1,827 bytes |

No reply size limit broke, and none was raised.

### Worth knowing

- **The status changes for 11 to 50 matches.** The reply was `partial` with exit code 0, because the page left matches unread. The page now holds them all, so it is `absent` with exit code 1, as a word with up to 10 matches already was. The release notes say so.
- **Over 50 matches,** the 25 named are the shortest of the first 50 the catalog sends, not of all of them. For "carcinoma", breast carcinoma isn't among them. The reply stays `partial`.
- **`next` for "diabetes"** offers diabetes mellitus, diabetes insipidus and prediabetes syndrome. Type 2 is in the notice only, as decided above.
- The same shape elsewhere: a cell line search, already set aside as 1639. No other search was changed.

### The two replies for "diabetes"

| | Before (main) | After |
|---|---|---|
| Status, exit code | `partial`, 0 | `absent`, 1 |
| Traits named | diabetes insipidus (MONDO_0004782), prediabetes syndrome (MONDO_0006920), family history of diabetes (EFO_0900004) | all 18: diabetes mellitus (MONDO_0005015), diabetes insipidus (MONDO_0004782), prediabetes syndrome (MONDO_0006920), gestational diabetes (MONDO_0005406), type 2 diabetes mellitus (MONDO_0005148), type 1 diabetes mellitus (MONDO_0005147), and 12 more |
| `next` searches | MONDO_0004782, MONDO_0006920, EFO_0900004 | MONDO_0005015, MONDO_0004782, MONDO_0006920 |
| Size | 909 bytes | 1,566 bytes |

### What ran

| What | Commit | Result |
|---|---|---|
| The trait cases, with main's code | 3d90bd8b9 | The new case fails, the other 4 pass |
| All 30 GWAS cases, the live words, `make docs-check` | 96cefe143 | Passed |
| The full check | eacf61b38 | 2,173 cases pass, `drug-purple-book/every-shipped-name` fails, and the check stops there |
| The two stages it didn't reach: library tests and the site build | eacf61b38 | Passed |
| The failed test by itself, on the still-crowded machine | eacf61b38 | Failed the same way, on another drug |
| The same test, with main's code | 8e6e0d071 | Passed |
| The same test, with this change, on two machines | eacf61b38 | Passed on both |

The failing test is one of the three in `sdlc/ideas.md`: a call waited 10 seconds for its turn. It failed at a load of 32 to 39 on 18 cores and passed at about 19. This change touches no drug code. **It has now failed twice more, which is what that line says should bring it back.** No test was skipped or loosened.

After 96cefe143 only the release note and this ticket changed, and after eacf61b38 only this ticket.
