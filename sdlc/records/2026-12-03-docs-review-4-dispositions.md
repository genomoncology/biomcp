# BioMCP fourth documentation review dispositions

| Finding | Disposition |
| --- | --- |
| Gene get by cytogenetic band | Suspected command gap. `biomcp get gene 7q34` returns `absent`. The guide now uses `biomcp search gene --band 7q34`. |
| Order of requested sections | Suspected help contract mismatch. `biomcp get gene KRAS pathways clingen` displays `clingen` before `pathways`, although help describes preserving caller order. The guide tells readers to look up the section by name. |
| Missing `next` | Documentation error. An absent data reply can omit `next` when it offers no follow-up. |
| ClinVar assertions with an rsID | Suspected refusal classification bug. `biomcp variant assertions rs113488022 --source clinvar` returns exit 4 and `failed`, with ClinVar `skipped` as `out-of-scope`. The guide shows the accepted ClinVar Variation ID and describes the current refusal. |
| Source value problems on a complete reply | Suspected status contract mismatch. `biomcp variant population CA123643` can return `complete` with `value.unknown` problems. The docs now tell readers to inspect `problems` independently. The core team can decide which problems should make a reply partial. |
| Closed output pipe | Documentation error. A downstream reader that closes a pipe early is handled quietly. A failed write such as a full destination is a local error. |
| Full text sources | Documentation error. The article text reader also supports Europe PMC. |
| Purple Book synchronization | Documentation error. `biomcp sync purple-book` can return `failed` with reason `unsupported`. The FDA CSV is imported through `--file`. |
| PMC Open Access PDF command | Documentation error in the source table. `biomcp help article pdf` lists Semantic Scholar. PMC's source page lists the declared full-text and supplement routes. |
| FDA 510(k) device-name search | Documentation error. `biomcp search diagnostic --source fda-510k --name cell-free` can return device matches. |
| Phenotype text search | Documentation error in the command note. The search uses Monarch to look up HPO terms. The old `--source hpo` selector is retired. |

The default-keyless example refresh covers OncoKB, Human Protein Atlas, MyGene.info and the quickstart's follow-up calls. The NCI example explicitly identifies the skipped source and missing key.
