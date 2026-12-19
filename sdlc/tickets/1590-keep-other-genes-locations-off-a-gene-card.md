# 1590 — Keep other genes' locations off a gene card

Status: COMPLETE.
Landed: ba31f6f8d14ff1f3e33d262c29accc0bd6d1a88b

## Outcome

A gene card never gives a location on a chromosome the gene is not on.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get gene CALM1` returns GRCh37 spans on chromosomes 14, 19 and 2. CALM1 is on 14; the others belong to CALM3 and CALM2. H3-3A also gets a chromosome 17 location, and H3C2 gets ten GRCh37 spans. MyGene's `genomic_pos_hg19` holds these and BioMCP copies them all.

## Starts from

- `positions` in `crates/biomcp-adapters/src/mygene/map.rs`.

## Decisions

- PM decision 2026-12-19: keep a GRCh37 span only when its chromosome agrees with the gene's HGNC location or its GRCh38 span. Genes on both X and Y (such as SHOX) keep both.
- When several spans remain on the right chromosome and no source field picks one, keep them and say the source lists several. Do not pick by position or size.
- When a span is dropped, note the source conflict once, briefly.

## Proof

- Cases for CALM1, H3-3A, H3C2, SHOX and an ordinary gene such as BRAF.

## Defers

- A second source for GRCh37 gene locations.
