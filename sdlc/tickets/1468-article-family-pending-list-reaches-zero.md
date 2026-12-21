# 1468 — Article family pending list reaches zero

Status: COMPLETE.
Landed: 64aa6e73157c6d430bedb314c0e1fe68012bb314

## Outcome

Family N's pending list is empty: the 32 publisher-value article fields that BioMCP still holds come from BioData records, and `wrappers.txt` holds only fields BioMCP computes.

## Why

Family N's first move (ticket 1463) set the pending list's ceiling to 32 so the debt stays counted; the 1.0 release needs zero allow-list entries.

## Starts from

- Starts from: 1463's handoff list of the 32; the BioData pair ticket's records; the family's ratchet ceiling.

## Keeps

- Keeps: every reply's values and article IDs; fetch and next-step IDs identical; reply schema bumps only where a shape changes.

## Proof

- Proof: the pending ceiling at 0; reply schemas regenerated; `make site-build`; the fast check.

## Report

- BioData pin: `9eb0156af061e203e6127ba41e7b9ab69104894d` in `Cargo.toml`, `Cargo.lock` and `deny.toml`, taken from main when this branch merged main after 1452 and 1462 landed; it holds the pair ticket's records (landed as e9cb7be). Before those merges this branch pinned e9cb7be, because later BioData main breaks drug adapters that only 1452 fixed (fast check 778).
- Search rows (`ArticleItem`) hold iCite's record nested as `counts` (the whole record iCite returns in the ordering request: `cited_by`, `cited_by_clinical`, `references` and a final `rcr`; absent when iCite states none; the count path is now `counts.cited_by`) and flatten `ArticleAccess` (open-access flag and licence) and `CitationClassification` (Semantic Scholar intents and influence); citation contexts are `CitationContext`. The JSON keys stay the same.
- Europe PMC access rows hold `ArticleAccess`; Semantic Scholar edges hold `CitationClassification` and `CitationContext`; Semantic Scholar search papers map venue, year, date and authors into `ArticleCitation` at decode, with their own problems so discovery checks are unchanged.
- Semantic Scholar's summary row is now a crate-private wire row; its counts and TLDR already land in BioData's `ArticleTldr`.
- JATS: front matter is `ArticleFrontMatter`, references `ArticleReference`, paragraphs `ArticleParagraph`, body rows `ArticleBodyBlock`, part kinds `ArticleBodyPartKind`, part context `ArticleBodyContext`; text replies flatten `ArticleBodyPart` and `ArticleBodyExcerpt`.
- Supplement sheets are `SupplementSheet` and rows `SupplementSheetRow`; indexing affiliations are `Affiliation`; LitVar IDs are `LitVarId`, checked when a disambiguation step is offered.
- Ratchet: `n_article` pending ceiling 0 with no lines. `wrappers.txt` lost eight lines (JATS paragraph and reference, the Semantic Scholar summary, the supplement first-row and sheet types and their fields, the text part kind) and gained none.
- Schema majors: article-page 13, article-edges 14, article-recommendations 13, article-supplement 9, article-text 10, article-evidence 8. Reference pages and help data regenerated.
- Flattening `ArticleCitationCounts` into search rows first advertised three counts the rows never fill at the top level, and the article help case's size ceiling caught it (focused jobs 234 and 705); review then asked for the record nested.
- Semantic Scholar reasons outside the listed citation intents are kept as text in `unlisted_intents` on search rows and citation evidence instead of becoming problems; article-evidence moves to major 8. `semantic_tables.rs` proves it on an edge row and on citation evidence, with no intents problem.
- The new `unlisted_intents` name in the citations and references help Fields lists pushed both over their measured ceilings (job 714). The `--source` line now reads "Graph provider; default iCite." (was "Graph provider; iCite remains the default."), so Markdown help and `--help`, which show no default column, still name the default; the recommendations `--offset` line drops its leading "Number of". Help ceilings did not move: citations step 1872 of 1875, references 1885 of 1888 (job 728). Job 714 also closed the `CitationContexts.influential` exception (closing list 154 to 153).
- Filling the whole iCite record grows rows under citation ordering. Measured in job 728 against the previous tip f9f15de, same replays, bytes of JSON stdout:
  - `article/citations/reach/citing.yaml` step 1: 4624 to 5264 (+640), within its 5378 budget, unchanged.
  - `article/citations/references.yaml` step 1, walked pages: 5214 to 5855 (+641), 5346 to 5985 (+639), 5263 to 5893 (+630), 3672 to 4111 (+439). Budget 5722 raised by the largest page's growth, 639, to 6361.
  - `article/litvar/reach/akt1-rsid-citations.yaml` step 1: 5629 to 6264 (+635), within its 6398 budget, unchanged; step 2: 14829 to 16710 (+1881), budget 15451 raised by that growth to 17332.
  - One step with no budget grew 17076 to 19425. No other article case step changed size.
- Each reply's row schema offers only what that reply fills (second and third reviews): article-page/13 rows (`ArticleSearchRow`) drop the citation-list fields `intents`, `influential`, `unlisted_intents`, `contexts` and `context_license` and keep `counts`, filled under `--sort citations`; article-recommendations/13 rows (`ArticleRecommendationRow`) also drop `counts`, since recommendations never call iCite; article-edges/14 rows keep all of them. The Rust row type and reply values are unchanged; the two row schemas are written by schema functions in `response/article.rs` as named, described definitions, so their reference pages list the row fields, with no new types (schema-only row types tripped the content-type ratchet in jobs 748 and 754; job 755 passed). (job 270 passed) `tests/schemas/article_rows.rs` checks that each left-out name is still a field of the shared row and absent from both narrowed rows.
- Focused jobs 679, 684 and 687 found compile, test-argument, schema and dropped-field slips, each fixed.
