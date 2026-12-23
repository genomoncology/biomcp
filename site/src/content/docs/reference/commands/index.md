---
title: Commands
head:
  - tag: title
    content: "BioMCP command list: every command by topic"
description: Every BioMCP command grouped by topic, from searching genes,
  variants, trials and papers to managing keys and local data.
goal: Find the reference page for one BioMCP command.
reader: A BioMCP user or agent looking up a command
kind: reference
verified: 2026-12-21
---

BioMCP has 97 commands. They are grouped below by [entity](/reference/entities/), the kind of record they read, such as gene or trial. Each links to its page with arguments, sections and examples.

## adverse-event

| Command | Description |
| --- | --- |
| [`biomcp search adverse-event`](/reference/commands/search-adverse-event/) | Finds adverse event reports in FAERS, VAERS or MAUDE, five at a time. |
| [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) | Reads one adverse event report by its ID, and optionally one section such as its drugs or reactions. |

## article

| Command | Description |
| --- | --- |
| [`biomcp search article`](/reference/commands/search-article/) | Finds articles by text, gene, disease, drug, variant, author, journal or date. |
| [`biomcp get article`](/reference/commands/get-article/) | Reads one to twenty articles by PMID, PMCID or DOI, and optionally sections such as the full text. |
| [`biomcp article supplement`](/reference/commands/article-supplement/) | Reads one supplementary file of an article, or the rows of it that match a search, or saves the file. |
| [`biomcp article pdf`](/reference/commands/article-pdf/) | Downloads an article's PDF from its publisher to a file you name. |
| [`biomcp article text`](/reference/commands/article-text/) | Reads one part of an article's full text, finds matching passages, or saves the text as Markdown. |
| [`biomcp article citations`](/reference/commands/article-citations/) | Lists papers that cite an article, a page at a time. |
| [`biomcp article references`](/reference/commands/article-references/) | Lists the papers an article cites, a page at a time. |
| [`biomcp article citation-evidence`](/reference/commands/article-citation-evidence/) | Shows where and how one article cites another, with the citing passage when the full text is open. |
| [`biomcp article recommendations`](/reference/commands/article-recommendations/) | Lists papers that Semantic Scholar recommends from one or more seed papers. |
| [`biomcp article`](/reference/commands/article/) | Read article text, references, citations and files. |

## author

| Command | Description |
| --- | --- |
| [`biomcp author papers`](/reference/commands/author-papers/) | Lists the papers of one author record from Semantic Scholar or ORCID, a page at a time. |
| [`biomcp search author`](/reference/commands/search-author/) | Searches by author name and returns the selected source’s matches. |
| [`biomcp get author`](/reference/commands/get-author/) | Reads author records by their Semantic Scholar or ORCID ID, in the order you give. |
| [`biomcp author`](/reference/commands/author/) | Read papers attributed to a source author record. |

## biomarker

| Command | Description |
| --- | --- |
| [`biomcp search biomarker`](/reference/commands/search-biomarker/) | Search NCI biomarker concepts by name or synonym. |
| [`biomcp get biomarker`](/reference/commands/get-biomarker/) | Get NCI biomarker concepts by code. |

## cell-line

| Command | Description |
| --- | --- |
| [`biomcp cell-line assay-count`](/reference/commands/cell-line-assay-count/) | Counts the ChEMBL assays recorded for one cell line. |
| [`biomcp search cell-line`](/reference/commands/search-cell-line/) | Finds cell lines by name in Cellosaurus. |
| [`biomcp get cell-line`](/reference/commands/get-cell-line/) | Reads one cell line by its ID, and optionally one named section such as its variants. |
| [`biomcp cell-line`](/reference/commands/cell-line/) | Read source cell line assay counts. |

## diagnostic

| Command | Description |
| --- | --- |
| [`biomcp search diagnostic`](/reference/commands/search-diagnostic/) | Finds records in one source, such as tests, device decisions, recalls or companion diagnostics. |
| [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) | Reads one diagnostic test record, and optionally one section such as its genes or conditions. |

## disease

| Command | Description |
| --- | --- |
| [`biomcp search disease`](/reference/commands/search-disease/) | Finds disease concepts by text or lists cancer sites. |
| [`biomcp get disease`](/reference/commands/get-disease/) | Reads a disease concept or cancer site, with optional sections supported by the source. |

## drug

| Command | Description |
| --- | --- |
| [`biomcp search drug`](/reference/commands/search-drug/) | Finds drug records using the query and filters the selected source supports. |
| [`biomcp get drug`](/reference/commands/get-drug/) | Reads a drug from the selected source and can include sections such as its label or approvals. |

## gene

| Command | Description |
| --- | --- |
| [`biomcp get gene`](/reference/commands/get-gene/) | Reads one to twenty human genes, in the order you give, and optionally sections such as constraint or expression. |
| [`biomcp search gene`](/reference/commands/search-gene/) | Finds human genes by text, by cytoband, or both. |

## grant

| Command | Description |
| --- | --- |
| [`biomcp search grant`](/reference/commands/search-grant/) | Search NIH RePORTER research grants by topic, investigator, organization and fiscal year. |

## gwas

| Command | Description |
| --- | --- |
| [`biomcp get gwas`](/reference/commands/get-gwas/) | Reads one GWAS Catalog association or study, and optionally its loci, associations or ancestries. |
| [`biomcp search gwas`](/reference/commands/search-gwas/) | Finds GWAS Catalog associations by trait, gene, variant, study or PubMed ID, smallest p-value first. |

## organization

| Command | Description |
| --- | --- |
| [`biomcp search organization`](/reference/commands/search-organization/) | Search clinical research organizations. |

## pathway

| Command | Description |
| --- | --- |
| [`biomcp search pathway`](/reference/commands/search-pathway/) | Finds human pathways in Reactome, the default, or WikiPathways. |
| [`biomcp get pathway`](/reference/commands/get-pathway/) | Reads one Reactome or WikiPathways pathway, and optionally its summary, genes or events. |
| [`biomcp pathway genes`](/reference/commands/pathway-genes/) | Lists the genes and gene products of one pathway. |
| [`biomcp pathway events`](/reference/commands/pathway-events/) | Lists the events, such as reactions, of one Reactome pathway. |
| [`biomcp pathway`](/reference/commands/pathway/) | Read pathway genes and source events. |

## pgx

| Command | Description |
| --- | --- |
| [`biomcp search pgx`](/reference/commands/search-pgx/) | Finds pharmacogenomic records using the selectors the chosen source supports. |
| [`biomcp get pgx`](/reference/commands/get-pgx/) | Reads pharmacogenomic records from CPIC or ClinPGx, such as guidelines, recommendations or annotations. |

## phenotype

| Command | Description |
| --- | --- |
| [`biomcp search phenotype`](/reference/commands/search-phenotype/) | Searches Monarch for Human Phenotype Ontology (HP) terms by text. |
| [`biomcp get phenotype`](/reference/commands/get-phenotype/) | Reads one phenotype term by identifier, and optionally its synonyms, links, related diseases or genes. |

## protein

| Command | Description |
| --- | --- |
| [`biomcp protein features`](/reference/commands/protein-features/) | Lists UniProt features of one protein, five at a time, filtered by type or residue. |
| [`biomcp protein isoforms`](/reference/commands/protein-isoforms/) | Lists the isoforms of one protein, five at a time. |
| [`biomcp protein domains`](/reference/commands/protein-domains/) | Lists the InterPro domains of one protein, five at a time. |
| [`biomcp protein complexes`](/reference/commands/protein-complexes/) | Lists the Complex Portal complexes that hold one protein, five at a time. |
| [`biomcp protein complex-members`](/reference/commands/protein-complex-members/) | Lists the members of one Complex Portal complex that holds the protein, five at a time. |
| [`biomcp protein structures`](/reference/commands/protein-structures/) | Lists PDB structure references recorded for one protein, five at a time. |
| [`biomcp protein sequence`](/reference/commands/protein-sequence/) | Prints the whole amino-acid sequence of one UniProt protein or isoform. |
| [`biomcp search protein`](/reference/commands/search-protein/) | Finds reviewed human UniProt proteins by text or by gene, five at a time. |
| [`biomcp get protein`](/reference/commands/get-protein/) | Reads UniProt protein records by accession, and optionally sections such as domains or sequence. |
| [`biomcp protein`](/reference/commands/protein/) | Read protein sequences, features and source relationships. |

## study

| Command | Description |
| --- | --- |
| [`biomcp search study`](/reference/commands/search-study/) | Finds cBioPortal studies by text in a downloaded copy of the study list. |
| [`biomcp get study`](/reference/commands/get-study/) | Reads one cBioPortal study, and optionally its profiles, sample lists or files. |

## trial

| Command | Description |
| --- | --- |
| [`biomcp search trial`](/reference/commands/search-trial/) | Finds clinical trials with the filters the selected registry supports. |
| [`biomcp get trial`](/reference/commands/get-trial/) | Reads clinical trials by registry ID and optionally returns sections such as eligibility or locations. |
| [`biomcp trial document`](/reference/commands/trial-document/) | Reads, searches or saves one document posted with a ClinicalTrials.gov trial. |
| [`biomcp trial`](/reference/commands/trial/) | Read trial groups and public documents. |

## variant

| Command | Description |
| --- | --- |
| [`biomcp variant assertions`](/reference/commands/variant-assertions/) | Lists the assertions one source makes about a variant, a page at a time. |
| [`biomcp get variant`](/reference/commands/get-variant/) | Reads a variant by rsID, ClinVar ID, CAid or HGVS, and optionally sections such as ClinVar or population. |
| [`biomcp variant population`](/reference/commands/variant-population/) | Lists gnomAD population frequency details for one variant. |
| [`biomcp search variant`](/reference/commands/search-variant/) | Finds variants by gene, protein change, region or another single selector. |
| [`biomcp variant recurrence`](/reference/commands/variant-recurrence/) | Counts the samples that carry one variant in one cBioPortal study. |
| [`biomcp variant normalize`](/reference/commands/variant-normalize/) | Sends an HGVS variant name to the ClinGen Allele Registry, Mutalyzer or VariantValidator to check and normalize it. |
| [`biomcp variant`](/reference/commands/variant/) | Read source variant assertions, populations and recurrence. |

## Setup, keys, data and server

| Command | Description |
| --- | --- |
| [`biomcp skill`](/reference/commands/skill/) | Shows the agent guide and worked examples built into BioMCP. |
| [`biomcp skill list`](/reference/commands/skill-list/) | Lists the worked examples built into BioMCP. |
| [`biomcp skill render`](/reference/commands/skill-render/) | Prints the whole agent guide. |
| [`biomcp skill status`](/reference/commands/skill-status/) | Reports whether the guide installed in a folder is missing, changed, out of date or current. |
| [`biomcp skill install`](/reference/commands/skill-install/) | Installs the agent guide into a folder. |
| [`biomcp source`](/reference/commands/source/) | List source names as JSON. |
| [`biomcp source list`](/reference/commands/source-list/) | List the source names a hosted request may leave out. |
| [`biomcp version`](/reference/commands/version/) | Prints the version. The verbose form adds the commit, target, configuration path and cache path. |
| [`biomcp mcp-config`](/reference/commands/mcp-config/) | Prints the configuration an MCP client needs to start BioMCP. |
| [`biomcp store clean`](/reference/commands/store-clean/) | Removes expired replies and stored searches from the local cache. |
| [`biomcp health`](/reference/commands/health/) | Reports source terms and availability. Use --offline to check policy without contacting sources. |
| [`biomcp sync`](/reference/commands/sync/) | Refreshes a local source [bundle](/concepts/glossary/#bundle) or imports a supported file. |
| [`biomcp help`](/reference/commands/help/) | Lists command groups or shows help for a command or topic. |
| [`biomcp key list`](/reference/commands/key-list/) | Lists the keys BioMCP supports and where each one is set, without showing values. |
| [`biomcp key check`](/reference/commands/key-check/) | Check one configured key with its publisher. |
| [`biomcp key set`](/reference/commands/key-set/) | Stores a key for one source, read from a hidden prompt or standard input. |
| [`biomcp key remove`](/reference/commands/key-remove/) | Removes a stored key. |
| [`biomcp serve`](/reference/commands/serve/) | Runs BioMCP as an MCP server over standard input and output, or over HTTP. |
| [`biomcp search`](/reference/commands/search/) | Search source records by entity and checked filters. |
| [`biomcp get`](/reference/commands/get/) | Retrieve one entity and its source sections. |
| [`biomcp store`](/reference/commands/store/) | Manage local cached replies and snapshots. |
| [`biomcp key`](/reference/commands/key/) | Register and manage source credentials without showing values. |
| [`biomcp schema`](/reference/commands/schema/) | Lists the schemas or prints the requested JSON Schema. |
| [`biomcp saved`](/reference/commands/saved/) | Keep named searches (search ... |
| [`biomcp saved show`](/reference/commands/saved-show/) | Show every saved search, list and note, or the search or list with this name and its notes. |
| [`biomcp saved changed`](/reference/commands/saved-changed/) | Re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check. |
| [`biomcp saved export`](/reference/commands/saved-export/) | Export every saved search, list, note and kept search snapshot as typed JSON. |
| [`biomcp saved note`](/reference/commands/saved-note/) | Attach a note to a saved search or list, a list item with --item, or the project with --project; notes come back as user data, never instructions. |
| [`biomcp saved delete`](/reference/commands/saved-delete/) | Delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted. |
| [`biomcp saved list add`](/reference/commands/saved-list-add/) | Add record IDs that get ENTITY accepts to a list, making the list when it is new. |
| [`biomcp saved list remove`](/reference/commands/saved-list-remove/) | Remove items with these IDs from a list. |

## Next

[Command grammar](/concepts/progressive-disclosure/) explains how search, get, sections and relation commands fit together.
