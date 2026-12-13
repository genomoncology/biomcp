# 1505 — No BioMCP schema ID republishes a BioData record

Status: COMPLETE.
Landed: 3162f47fd7ead8e0a914d99fd79a56853d1bb064

## Outcome

No BioMCP schema ID republishes a BioData record. `gene_discovery::Match`, its registration, its schema file `gene-match.json` and its `wrappers.txt` line are deleted. `ArticleHeader` is replaced by `biodata::ArticleCitation` directly, and `article-header.json` and its registration go. Replies are unchanged.

## Why

The 1.0 adversarial review (2026-12-12, finding R4, blocking): `biomcp.gene-match/2` and `biomcp.article-header/5` have the same shape as BioData's `biodata.gene-match/1` and `biodata.article-citation/1`. Neither was ever released: public v0.9.3 has no such schema, so there is no contract to keep. The PM's earlier ruling (Relay question 1765) to keep `Match` is withdrawn. Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." The 1.0 baseline cut (1495) would freeze both, so they go first.

## Starts from

`crates/biomcp-types/src/response/gene_discovery.rs:4-13`, `tests/schemas.rs:125,167`, `crates/biomcp-types/src/article/card.rs:40`, `crates/biomcp-adapters/src/pubmed/map.rs:131`, `wrappers.txt`, the checked-in schemas and site pages. Removing a schema ID needs a schema review entry against the current baseline; 1495's cut empties the reviews afterwards.

## Keeps

Reply JSON byte-identical; no check loosened.

## Proof

`make schema-generate` with no drift; `make schema-release-check`; the article and gene cases; the fast check.

## Report

- `gene_discovery::Match`, its re-exports, its registration, `gene-match.json` and its `wrappers.txt` line are gone. `ArticleHeader` is gone: `AuthorPublication.paper` holds `biodata::ArticleCitation`, the PubMed, Europe PMC and Semantic Scholar adapters name `ArticleCitation` without an alias, and `article-header.json`, its registration and its `wrappers.txt` line are gone.
- The release check had no way to review a removed schema ID: it refused any baseline file with no registered contract. `release/schema-reviews.json` gains a `removals` kind (`schema`, `review`), bound to the exact baseline `$id` with a non-empty review, with a unit test for near misses and unknown fields. It holds `biomcp.gene-match/2` and `biomcp.article-header/5`. 1495's baseline cut empties it with the rest.
- Job m5:995 found one missed `.0` access in the author query (fixed). Job m5:1000 on 661039e: `make schema-generate` with no drift; the release check with the removal reviews stripped fails naming exactly `article-header` and `gene-match`; `make schema-release-check` and the removal unit test pass; `make ratchets` passes; the article, gene and author cases pass on main (ee61c4e) and the tip. The transcript comparison: of 400 captured steps, 315 are byte-identical, 3 differ only in a per-run temp folder and 82 only in the pool ID and its created/expires clock values. `scripts/reply_diff.py` flags 9 of those pool-value steps, so the job stopped there; the docs check and site build ran in the next job.
