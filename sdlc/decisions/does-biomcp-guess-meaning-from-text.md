# Does BioMCP guess meaning from text?

**Answer:** Never. BioMCP builds a request, sends it, reads the reply, fills typed values and prints them. It has no patterns that spot genes, drugs, diseases or variants in free text; no hand-made lists of terms, synonyms or stopwords; no query rewriting or retries with altered queries; no intent detection or keyword routing; no score blends or rerankers; and no special cases for particular inputs. An ambiguous name comes back as candidates.

These are allowed, because they are mechanical or come from a source:

- Parsing an input the caller marked with an option or prefix, by a published standard such as HGVS.
- A source's own names and matching rules, returned as candidates when they tie.
- Fixed request construction that the reply echoes, such as the order of terms in a PubMed query.
- Removing duplicates by identifier, and stated layout rules such as taking turns by source rank.
- A sort the caller asks for.
- A name search may also run the other names a source gives for that exact name: the drug sources' names for a drug; HGNC's approved and previous symbols and UniProt's synonyms for a gene.
- A trial search may try other spellings of a protein change, unless `--exact-term`, and a broader sponsor or facility search when the first finds nothing.

The reply names every such retry. The code also tries an unknown gene name once without its hyphens, spaces or leading "c", which no source states. That stays for now, because the reply names it (Jarvis, December 21, 2026).

**Why:** Ian, October 24, 2026, after an audit found about 45 text hacks in BioMCP 0.9. What 0.9 guessed, sources can state: LitVar2 and Europe PMC for variant spellings, MONDO and MeSH for diseases, and the drug sources for drug names. The drug name case is his too (November 6, 2026).
