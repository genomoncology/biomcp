# 1575 — Find a trial's papers when the trial name is searched

Status: COMPLETE.
Landed: 6a91f59fcf23d29e2e646fb4142961256ae68747

## Outcome

Searching articles for a trial's name finds that trial's papers, or says the name was not matched and what to try.

## Why

On dc7a0b3e9, 2026-12-18, `biomcp search article SERENA-4` answers `complete` with one paper, "On scrapie interference and artificial prions." PubMed's own reply is the same: esearch for `SERENA-4` gives count 1 (PMID 15488657) and `SERENA-4[tiab]` gives 0. `SERENA-4 camizestrant` gives 0. `--source europepmc --sort date` gives 24,784 hits, newest first, none about the trial on the first page; Europe PMC's own count for the unquoted text is also 24,784, and 481 for the quoted text. KEYNOTE-189, DESTINY-Breast04, CheckMate 067 and MARIPOSA-2 work well, so the fault is not every trial name.

## Starts from

- The article search path and its PubMed and Europe PMC query building. Find out first why PubMed misses the SERENA-4 papers, for example by trying `SERENA 4`, `SERENA AND 4` and `SERENA AND camizestrant`. The cause above is not yet known.

## Decisions

- PM decision 2026-12-18: fix by a general rule for hyphenated name-plus-number text, never a list of trials. Say in the reply which form was searched. Do not widen a search that already works.

## Keeps

- The four working names above keep their first results. Text the user quotes stays exact.

## Proof

- Recorded cases for SERENA-4 alone and with camizestrant, on PubMed and Europe PMC, and one working name unchanged.

## Defers

- Ranking changes for ordinary topic searches.

## Report

### Reproduced causes (live, 2026-12-18)

1. **PubMed (`SERENA-4`, `SERENA-4 camizestrant`)**:
   - SERENA-4 (`NCT04711252`, `ACTIVE_NOT_RECRUITING`, 0 ClinicalTrials.gov references) has **no PubMed title/abstract papers** (`SERENA-4[tiab]`, `"SERENA-4"[tiab]`, `"SERENA 4"[tiab]`, `SERENA4`, and `NCT04711252` all return 0 on PubMed; `TITLE:"SERENA-4"` and `ABSTRACT:"SERENA-4"` both return 0 on Europe PMC).
   - Unquoted `SERENA-4` returned 1 unrelated paper (PMID 15488657, "On scrapie interference and artificial prions", 2004) because PubMed translates `SERENA-4` to `"SERENA-4"[All Fields]`, normalizes hyphens to spaces, and matched `"Villa Serena 4 p. Sud"` in that paper's author affiliation.
   - `SERENA 4` (`"SERENA"[All Fields] AND "4"[All Fields]`, 1,224 hits), `SERENA 4 camizestrant` (12 hits, all SERENA-1/-2/-6 or reviews; only PMID 40788187 mentions SERENA-4 in its bibliography), and `SERENA AND 4` (0 hits because PubMed parses bare `4` after `AND` as `4[UID]`) do not find SERENA-4 title/abstract papers.
   - Meanwhile, other hyphenated trials whose PubMed papers omit the hyphen (e.g., `ADAURA-2` -> `ADAURA2`: 0 -> 3; `TROPION-Breast-01` -> `TROPION-Breast01`: 0 -> 17) return 0 under the hyphenated form and match under the de-hyphenated spelling.
2. **Europe PMC (`SERENA-4`, `SERENA-4 camizestrant`, `--sort date`)**:
   - Confirmed: Europe PMC's Lucene parser splits unquoted hyphenated name-plus-number tokens on `-` into `AND`-ed terms (`SERENA-4` -> `SERENA AND 4`, 24,784 hits; `SERENA-4 camizestrant` -> 223 hits; `KEYNOTE-189` -> 3,725 hits; `MARIPOSA-2` -> 1,599 hits).
   - Bare quoted `"DESTINY-Breast04"` disables Europe PMC's default relevance boost, whereas parenthesized `("DESTINY-Breast04")` keeps both exact phrase matching and the exact top relevance results for `KEYNOTE-189`, `DESTINY-Breast04`, and `MARIPOSA-2`, while narrowing `SERENA-4` from 24,784 to 481 open full-text mentions and `SERENA-4 camizestrant` from 223 to 49.

### Changes

- `crates/biomcp-types/src/query/article_hyphen.rs` (exported via `query/mod.rs` and `lib.rs`): shared general rule for unquoted hyphenated name-plus-number tokens (`is_hyphenated_name_number`, `dehyphenated_name_number`, `europepmc_hyphen_phrase`, `pubmed_hyphen_fallback`) that skips user-quoted text, fielded syntax, dates, and hyphenated adjectives; plus `ArticleSearch::without_hyphenated_name_numbers`.
- `crates/biomcp-adapters/src/pubmed/query.rs` & `mod.rs`: leaves working PubMed searches (`count > 1` or a verified title/abstract single hit) and quoted text untouched; when an unquoted hyphenated name-plus-number query returns `<= 1` hit, verifies `("<token>"[Title/Abstract] OR "<dehyphenated>"[Title/Abstract])`, adopts de-hyphenated matches with disclosure, and discards non-title/abstract false positives when 0 match, adding guidance naming the searched forms and what to try.
- `crates/biomcp-adapters/src/europepmc/query.rs` & `crates/biomcp-query/src/article/sources.rs`: rewrites unquoted hyphenated name-plus-number tokens as parenthesized exact phrases `("<token>")` (or `"<token>"` inside existing parentheses), keeping user-quoted text verbatim and disclosing the searched form in `term` and a source notice.
- `crates/biomcp-query/src/article/next.rs` & `mod.rs`: when PubMed reports an unmatched hyphenated name-plus-number, offers `--source europepmc` (and dropping the unmatched token when another topical selector remains) instead of suggesting a redundant `strict_pubmed()` step; bumps `biomcp.article_search_current/4` cache key.
- Tests & recordings: unit tests in `crates/biomcp-types/tests/query.rs`, outside-in CLI tests in `crates/biomcp/tests/runner/article_hyphen.rs`, and live-recorded cases in `tests/cases/article/search/trial-name-hyphen.yaml` with 19 replies under `tests/replies/article/search/trial-name-hyphen/`.
