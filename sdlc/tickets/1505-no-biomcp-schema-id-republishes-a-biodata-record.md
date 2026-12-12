# 1505 — No BioMCP schema ID republishes a BioData record

Status: OPEN.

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
