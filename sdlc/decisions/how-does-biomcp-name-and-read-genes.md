# How does BioMCP name and read a gene?

**Answer:** HGNC, kept as a local file, owns gene identity: approved symbols, previous symbols, aliases and withdrawn status. Genes are human only.

- An alias that fits several genes returns ranked candidates and how each matched. BioMCP never picks one.
- The card carries the full RefSeq summary with its date, and positions on both genome builds.
- A gene's trials, articles and drugs live in those entities' own searches. The card points to them with the resolved symbol.
- Left out: Enrichr, Gene Ontology, DisGeNET and KEGG.
- OncoKB answers only with the user's key.

**Why:** Ian, October 24, 2026. One identity source means one answer, and a guess between two genes is a wrong answer half the time. STRING partners are on the [protein](how-does-biomcp-read-proteins.md) and grants are their own search, so neither is a gene section.
