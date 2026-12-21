# 1417 — ids-and-names-in-other-forms

Status: COMPLETE.
Landed: 1216dc74f8e4862f5aa546ee4638cb32034eec53

Milestone: 10

## Outcome

Each of these returns the record or an honest pointer, not `absent` or a false error: `get phenotype HP:0001275 diseases` (alternate ID; point to HP:0001250 as the card does); `get protein P2RY12`, `P2RY13`, `B3GAT1`, `H2AC11` (gene symbols shaped like accessions: try as a gene symbol before answering); merged rsIDs `rs8175347`, `rs4134713`, `rs1801711`, `rs199826652` (say what they merged into); `get variant "MTHFR C677T"` and `"F5 R506Q"` (when a gene-and-protein lookup finds nothing, say the name may be a legacy or DNA-level name and offer a search); `get article PMC6711238` (in PMC with no PMID); `get gene NCBIGene:7157`, `get protein EGFR_HUMAN` (unsupported ID forms are usage errors naming the supported forms, or are supported).

## Why

Findings S2, S3, S4 and S5 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`.

## Proof

- Proof: one case per item from saved replies, failing before the change.

## Starts from

- Starts from: findings S2 to S5 with their file references (`phenotype/obsolete.rs:13`, `biomcp-types/src/protein/query.rs:42`, `pubmed/query.rs:114`).

## Keeps

- Keeps: existing ID forms, the 1405 retries, byte ceilings.

## Defers

- Defers: legacy variant name translation (C677T to A222V): after launch, with a clinical reviewer.
- Defers: the trial country aliases (`--country USA`, `US`, `UK`) and the rest of finding S5 (companion-diagnostic biomarker wording, symbols that are another gene's alias, free-text trial conditions) to 1430 (same-question-notices).

## Changes

- Changes: the resolvers named in the findings, cases.

## Added from the 1415 sweep review

The live sweep lists these as refused today; each is a standard way to write the question and should answer or explain the accepted form: `get variant "CFTR p.Phe508del"` (three-letter protein notation), `TP53 R213X` (X for stop), frameshift short forms such as `BRCA1 E23fs`, `search trial --country USA` or `UK`, `get protein B3GAT1` (a gene symbol refused as a deleted accession), and study IDs in upper case. See `sdlc/records/1415/same-question-debt.md` on the 1415 branch.

## Added from the 1423 review

`article citations PMC6711238 --source semantic-scholar` (and `article references`) still say `absent` after asking only PubMed for a PMC ID PubMed does not index (`crates/biomcp-query/src/article/semantic_edges.rs`, `resolve_input`, near line 197). Route a PMC-only ID through the same PubMed-then-Europe-PMC lookup 1423 added before asking Semantic Scholar, or verify live that Semantic Scholar's own PMC ID lookup is trustworthy.

## Added 2026-12-08: legacy variant names

Legacy variant names such as `MTHFR C677T` (and `A1298C`, `Factor V Leiden`, `HFE C282Y`) resolve through the names the sources themselves carry (ClinVar, dbSNP, LitVar synonyms) to the HGVS variant, or say `partial` with candidates; no clinical judgement, only the sources' own synonym data.
