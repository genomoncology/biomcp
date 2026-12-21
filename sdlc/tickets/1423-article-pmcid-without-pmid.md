# 1423 — article-pmcid-without-pmid

Status: COMPLETE.
Landed: e02045c8c872809820206a3a05210eb72bef71fa

Milestone: 10

## Outcome

`get article PMC6711238` opens the article, as `get article 10.3201/eid2509.ac2509` already does. A PMC ID that PubMed does not index is checked in Europe PMC (or PMC's ID converter) before the reply says `absent`, the same way a DOI lookup already falls back. `absent` is said only when every source that can hold the ID has said so.

## Why

The first nightly live same-question sweep (2026-12-08) failed on `article.get.pmc-only`: the PMC ID said `absent` (exit 1) while its DOI opened the same article with `pmcid` PMC6711238. A complete-looking wrong answer on an ordinary ID.

## Proof

- Proof: a saved-reply case where the PMC ID and the DOI open the same article, failing on main; the live sweep group `article.get.pmc-only` agrees; `make landing-gate` passes.

## Starts from

- Starts from: the article get path for PMC IDs and the DOI fallback in `crates/biomcp-query/src/article/`.
