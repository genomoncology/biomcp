# 1374 — identity-needs-evidence

Status: COMPLETE.
Landed: 9fbb27a4693433702c58d3170826dee6981dde79

Milestone: 10

## Outcome

A get answers only with an identity it can show. Each resolver returns the requested and observed keys, the namespace or build, the remaining candidates and the selection basis, and the returned ID is verified at the read boundary, fallback and multi-hit branches included. A name search may produce candidates; only an exact verified key or a proved winning rank answers a get. On these routes:

1. `get cell-line DB:accession` (Cellosaurus): candidates are checked for the qualified cross-reference (database and accession), the native total is reported, and unverified candidates aren't presented as a complete answer. `get cell-line PharmacoDB:1` no longer returns five complete candidates that lack `PharmacoDB:1`.
2. `get drug NAME essential-medicines` and the direct medicine lookup (WHO eEML): a reply whose `@id` doesn't match the requested recommendation or medicine is refused, not credited to the requested ID. Semantic Scholar TLDR records without an identifier get the same check.
3. `get drug NAME --source mychem`: discovery doesn't stop at the first drug-bearing exact match when a later hit could win or tie the advertised rank; the total is the candidates examined, and an early stop says so.
4. `get article DOI-or-PMCID` and the Semantic Scholar citations, references and citation-evidence joins that use it: when PubMed ESearch reports more matches than it delivered IDs, the resolver doesn't settle on the one ID it got.
5. `get gene` with a withdrawn HGNC symbol shared by several rows returns them as candidates, not the first.

## Why

Mechanism 3 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked third (3 scenarios for 8 units). **The analysis marks it as blocking 1.0.** A lookup that takes identity from the query, a secondary index or search rank attaches someone else's valid data to the requested ID. The Gavreto lookup and the earlier ClinVar and DOI misses are historical relatives. The analysis's evidence lines: `crates/biomcp-adapters/src/cellosaurus/identity.rs:21–32`, `crates/biomcp-query/src/cell_line/get.rs:97–115`, `crates/biomcp-adapters/src/who_eml/raw.rs:8–34`, `crates/biomcp-query/src/drug/name_pages/native.rs:201–233` and `crates/biomcp-query/src/drug/openfda_label/recovery.rs:21–61`.

## Proof

- Proof: regression witnesses on 56f25ca7e. The analysis ran these on the f7ac21c53 candidate and traced the same code at 56f25ca7e; rerun each on 56f25ca7e:
  - Item 1, live: `biomcp get cell-line PharmacoDB:1` gives `complete` with candidates CVCL_D3RD, CVCL_D3RC, CVCL_UB79, CVCL_EK56 and CVCL_EN13, none of which carries a PharmacoDB cross-reference with accession 1. Capture it as a recording.
  - Item 2: copy `tests/replies/drug/who-eml`, replace the body of `/recommendations/1004` with the native body of 1022 including its `@id`, and run `get drug dabigatran essential-medicines`: `complete`, both recommendations read "Venous thromboembolism".
  - Item 3: in `tests/replies/drug/name-get-pages`, swap first-page hit zero with second-page hit five for "Late therapy" and give second-page hit one that proprietary name, then run `get drug 'Late therapy' --source mychem`: `complete`, basis generic, total 1, with an exact brand on page two.
  - Item 4: copy `tests/replies/article/get/doi`, set `esearchresult.count` to `"2"` keeping its one ID, and run `get article 10.3389/fcell.2020.573599`: `complete` with PMID 33123537.
- Proof: outside-in CLI and typed-MCP cases for each item, plus a case per route showing a source-stated alias still resolves.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: Cellosaurus `crates/biomcp-adapters/src/cellosaurus/mod.rs:123–131,146–150,178–185`; WHO eEML `crates/biomcp-adapters/src/who_eml/raw.rs:175–179`, `who_eml/read.rs:151–161`, `who_eml/medicine.rs:9–24`, `crates/biomcp-query/src/drug/who_eml.rs:38–54`; Semantic Scholar `crates/biomcp-adapters/src/semantic_scholar/graph.rs:19–28`, `semantic_scholar/summary.rs:11–35`; MyChem `crates/biomcp-adapters/src/mychem/names.rs:61–91`, `crates/biomcp-query/src/drug/name_pages/native.rs:189–233`, `drug/resolve/named.rs:64–97,247–285`, `tests/cases/drug/name-get-pages.yaml:3–19`; PubMed `crates/biomcp-adapters/src/pubmed/raw.rs:36–47`, `pubmed/query.rs:104–135`, `crates/biomcp-query/src/article/get.rs:82–126`, `article/semantic_edges.rs:197–221`, `article/evidence/graph.rs:27–49`; HGNC `crates/biomcp-adapters/src/hgnc/raw.rs:85–98`, `hgnc/mod.rs:123–139`, `crates/biomcp-query/src/gene/resolve.rs:94–110,166–190`.

## Keeps

- Keeps: source-stated aliases and the no-text-heuristics decision (`sdlc/decisions/2026-10-24-no-text-heuristics.md`); an unanswered lookup stays distinct from absence; the Gavreto DailyMed recovery from 1358.

## Defers

- Defers: nothing.

## Changes

- Changes: the shared read and resolution owners, the Cellosaurus, WHO eEML, Semantic Scholar, MyChem, PubMed and HGNC bindings, and their cases.
