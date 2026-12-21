# 1595 — Name ClinVar variants in search and keep UniProt's isoform transcripts and disease notes

Status: COMPLETE.
Landed: d54a15e3950934edc8eaf18cdc59ed32e2031ffa

## Outcome

ClinVar search rows and the `clinvar` section name the variant and its classification, and protein replies keep the isoform transcripts and disease notes UniProt states.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `search variant --gene MET --coding 'c.3028G>A'` returns only `clinvar:983225`, with no name or classification. Agents in `met-ex14-isoform` and `histone-h3-nomenclature` read eight records twice. The search by review status already returns names.
- `protein isoforms P08581` omits the transcripts UniProt states for each isoform, and one agent spent about 12 calls looking for them.
- UniProt disease comments are fetched and dropped. Ticket 1228 deferred them until a case needed them; `heme-bitopertin` needs them.

## Starts from

- `crates/biomcp-adapters/src/clinvar/` and the variant query's `direct.rs`; the UniProt adapter; `tests/dropped_fields/uniprot.txt`; ticket 1228.

## Decisions

- PM decision 2026-12-19: show ClinVar's own title, and each classification with its type, kept apart as ClinVar does.
- Do not add a request per row. Use one summary request for the page.
- Show UniProt's isoform transcripts in the isoforms reply and its disease notes in a named section, not in the short card.
- If a shared BioData type lacks a field, ask the PM before changing the BioData pin.

## Proof

- Cases for a one-row and a several-row ClinVar search, a variant with germline and somatic classifications, P08581 isoforms, and a protein with and without disease notes.

## Defers

- Exon counts, which need a new source.
