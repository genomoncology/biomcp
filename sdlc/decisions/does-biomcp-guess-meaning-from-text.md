# Does BioMCP guess meaning from text?

**Answer:** Never. BioMCP builds a request, sends it, reads the reply, fills typed values and prints them. It has no patterns that spot genes, drugs, diseases or variants in free text; no hand-made lists of terms, synonyms or stopwords; no query rewriting or retries with altered queries; no intent detection or keyword routing; no score blends or rerankers; and no special cases for particular inputs. An ambiguous name comes back as candidates.

These are allowed, because they are mechanical or come from a source:

- Parsing an input the caller marked with an option or prefix, by a published standard such as HGVS.
- A source's own names and matching rules, returned as candidates when they tie.
- Fixed request construction that the reply echoes, such as the order of terms in a PubMed query.
- Removing duplicates by identifier, and stated layout rules such as taking turns by source rank.
- A sort the caller asks for.

Some searches run more than the typed words. The reply names every such retry.

| Search | What else it tries | Whose ruling |
|---|---|---|
| Drug name | The other names drug sources give that exact name | Ian, November 6, 2026 |
| Gene name | HGNC's approved and previous symbols, then UniProt's synonyms | PM, December 8 |
| Protein change in trials | Its other spellings, unless `--exact-term` | PM, November 12 |
| Trial sponsor or facility | The registry's broader search, after zero matches | PM, October 30 |
| Unknown gene name | Once without hyphens, spaces or a leading "c", which no source states | Jarvis, December 21: it stays until 1.1 |

**Why:** Ian, October 24, 2026, after an audit found about 45 text hacks in BioMCP 0.9. Sources can state what 0.9 guessed.
