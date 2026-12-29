# BioMCP 1.0

BioMCP 1.0 retrieves source records for cancer care and human health research through the CLI and MCP. Upgrade existing `biomcp-cli` installations with their package manager.

Drugs@FDA search rows and approvals now link to FDA’s application overview in `identity.url`. The application card carries the same link in `header.url`. Include `identity.url` in `--fields` or the MCP `fields` list to select the link in a search.

From 1.0.1, when the install folder is not on your `PATH`, the Mac and Linux installer ends by saying so and prints the one line that fixes it for bash, zsh or fish. It also says when a different `biomcp` on your `PATH` will run instead. It never edits your shell's settings.

From 1.0.1, the PyPI page for `biomcp-cli` says what BioMCP does and how to install it, and the MCP registry entry also lists the hosted server, https://biomcp.org/mcp.

## Corrections to source replies

- For two-drug brands such as Entresto and Symbicort, an interaction check that covers only one drug says `partial`, names both drugs and gives a command to check the other, even when you specify a partner. If BioMCP cannot read the current FDA listing for a brand, it keeps the interactions it found and warns that other ingredients may be missing.

- When PubTator cannot retrieve a paper, you can still read the article summary and try again for the annotations.

- Each link in a drug’s label history opens the DailyMed label for the date and version shown.

- When a search uses several names for a drug, BioMCP warns if it could read only some of the matching articles.

- Drug and device safety searches flag dates after the newest report in the FDA data and omit later months from the table.

- Trial searches recognize alternative spellings of BRAF V600E and also look for changes at position 600 when you specify BRAF separately.

## Moving from biomcp-python 0.7.3

`biomcp-python` now installs `biomcp-cli` at the same version. Upgrade with `pip install --upgrade biomcp-python`. Stdio clients can keep `biomcp run` and refresh their tools. HTTP clients need Streamable HTTP at `/mcp`. Pin `biomcp-python==0.7.3` if you still import `biomcp`. See the [migration steps](../docs/upgrade.md#move-from-biomcp-python-073).

## Breaking changes for 0.9 users

JSON replaces Markdown as the default CLI output. Select `--format md` or set `"format": "md"` in configuration for Markdown. MCP always returns JSON. Scripts must read the new response envelopes and entity schemas instead of parsing 0.9 output.

`biomcp serve` lists two compact MCP tools by default. `search_tools` finds a tool by task or loads one tool's definition by `name`, and `call_tool` runs it. See the [MCP tools reference](../docs/reference/mcp-tools.md).

This changes what an existing setup gets:

- A client that starts plain `biomcp serve` no longer lists `biomcp`, `search` and `fetch`. To keep them, start `biomcp serve --tool-mode single` or set `"mcp_tool_mode": "single"` in configuration. The `biomcp` tool accepts a CLI argument array.
- A server already set to typed mode now lists the compact tools too. To list every typed tool, start `biomcp serve --catalog full` or set `"mcp_catalog": "full"`.
- `search_tools` no longer accepts `names`. Load one definition per call by `name`, and make parallel calls for several.

Explicit configuration wins over the defaults, and flags win over configuration. The typed catalog has 18 tools: 13 entity tools (`gene`, `variant`, `disease`, `drug`, `trial`, `article`, `protein`, `pathway`, `phenotype`, `adverse_event`, `diagnostic`, `cell_line` and `study`) plus `biomcp`, `help`, `search`, `fetch` and `saved`. A server run with `--hosted` offers `saved` only when started with `--saved-folder`. An entity tool takes `action` and one object named after the action, for example `gene` with `{"action":"get","get":{"id":"BRAF"}}`. Every search takes its text as `query`, every get takes its record ID as `id`, and sections go in `section`; an ID, a section or any list argument may be one string or a list. The server also reads `input`, `text`, `name`, `keyword`, `keywords` and `sections` as the argument they mean, and section words are plain text it checks. Every registry command is reachable through a typed schema. Available tools and source choices follow the server's policy; use its `tools/list` response for the current catalog.

From 1.0.4, an entity tool answers a call that can mean only one thing, and its reply says in `read_as` which call it answered. `{"search":{"condition":"melanoma"}}` needs no `action`, a trial search takes `drug` for `intervention`, several statuses, and a site's `city` or US `state` (with the United States as its country), an article search takes `title` in `fields`, and a protein action takes `id` or a `gene` with one reviewed protein. A call that could mean two things is still refused, as is one that couldn't be read without leaving out something you sent. If no protein is found for a gene, `not_read` names the call that was not read and why. The [MCP tools reference](../docs/reference/mcp-tools.md) lists every reading. A call that worked before gives the same reply as before.

Typed MCP errors name tools, actions and fields. If you request CPIC recommendations or guidelines by drug alone, follow `next` to see the genes CPIC pairs with the drug and each pair's `cpiclevel`.

Command help now includes summaries from shared command metadata, and typed tool descriptions use those summaries. `help` accepts a command path and returns the existing command help. For `get` errors, follow the returned `next` action: an identifier with the accepted shape but no source record keeps its existing help advice.

Run `biomcp mcp-config` to generate stdio wiring for the installed executable. The client starts plain `biomcp serve`, which lists the compact tools unless your configuration selects another list. HTTP uses `biomcp serve --http [ADDR]` with `/mcp`; it refuses browser origins and requires allowed hosts for non-loopback listeners. Hosted deployments need caller credential isolation and source pacing configuration. See the [MCP setup](../README.md#connect-an-mcp-client).

The [upgrade table](../docs/upgrade.md#commands) maps 0.9 commands, options and sections to their 1.0 replacements and explains which capabilities are unavailable. The [1.0 command reference](../docs/reference/commands.md) gives accepted arguments. Major changes include:

- Replace global `-j` and `--json` with `--format json`. Replace `--no-cache` with `--fresh`; this requests fresh source replies under the 1.0 store rules.
- Run `mcp-config` without `--absolute-path`; it always prints the executable's absolute path. Keep `--client CLIENT` for client-specific configuration.
- Use positional text for `search author` and `search cell-line`; their `-q` and `--query` options retire.
- Use `get ENTITY` with repeated IDs instead of batch wrappers. Use trailing section words instead of batch `--sections`.
- Use `sync SOURCE` for stored bundles and `store clean` for expired replies and collections. `cache clean --dry-run`, `--max-age` and `--max-size` have no maintenance-policy replacement.
- Use returned `--next-page` and `--pool` commands for continuation. Keep the returned argument arrays and policy settings together. Trial `--offset` can read a page directly from ClinicalTrials.gov. Follow the returned `--next-page` for consistent paging and to go beyond the registry’s offset limit. Hidden sessions do not identify the new collections.
- Use explicit entity search and get commands. Discover, chart generation, local study analysis, self-update and automatic text-based classification or identity merging retire. Patient reading moves to 1.1.
- Trial discovery's `--variant` and `--criteria` search other spellings of a protein change, or only the typed text with `--exact-term`; mutation and biomarker aliases and semantic therapy-line filters retire. Discovery never determines eligibility.
- Article downloads use exact file selections and `--save PATH`. Text readers, PDFs and supplements have separate commands. HTTP MCP refuses file saves. Plain `serve --http` refuses `article pdf` and `trial document --save` before asking a source. Trial documents can be read in parts or searched for a phrase with its PDF page.
- Variant normalization uses `--source`, `--hgvs` and explicit builds. Variant source assertions, population and recurrence use their named commands. No source score becomes a clinical classification.


## Publisher dates

Readable dates still use strings at the precision the publisher gives. An unreadable date in the fields below is returned as `{"kind":"source_text","value":"…"}` with the publisher's text. Comparisons and date filters use checked calendar dates. A malformed date that affects a calculation still carries the corresponding problem.

| Source | Fields that can carry publisher text |
| --- | --- |
| PubMed, Europe PMC and Semantic Scholar | `date`, `electronic_date` and author-paper `publication_date`, where supplied |
| ORCID | Work `publication_date` from the source's year, month and day |
| ClinicalTrials.gov and NCI | Dates in `start`, `primary_completion` and `completion`, plus `updated`, `results_first_posted` and document `date`, where supplied |
| ClinVar and ClinGen Evidence Repository | Attribution `evaluated`, assertion detail `approved` and `published` |
| UniProt | `first_public`, `last_annotation_update`, `last_sequence_update` and section attribution `evaluated` |
| MyGene | RefSeq summary `dated` |
| Cellosaurus and ChEMBL | Cell-line `created` and `updated`, and source release `updated` |
| EMA and Drugs@FDA | Regulatory event `dates[].date`, application document `date`, latest submission `date` and the record `updated` date |
| openFDA labels | `effective_date`, `revised` and `updated` |
| FDA drug and device recalls | `initiated`, `reported` and device `classified` |
| FDA companion diagnostics and safety communications | `row_date`, `date`, `issued` and `updated` |
| WHO | `prequalified_on` and essential medicine decision `date` |

Purple Book keeps its publisher date cells in the existing text fields. FDA withdrawal rows still retain their published date text. If an openFDA dataset date is unreadable, the source notice preserves it and page agreement uses the checked date only. A missing PubMed summary leaves its own reference page partial. Later pages report the summaries they actually received.

## Error reply schema

CLI and MCP error replies use `biomcp.error/5`. Update validators that pin the earlier schema ID. The schema lists the error messages that BioMCP can emit.

From 1.0.1, the error line on a terminal and the `--format md` error view say what to type: they fill in the option and its accepted values instead of naming the reply's fields. Messages for most options and commands that 1.0 removed say so, and `search drug --target` and `gene drugs` offer the `get protein ID chembl` call in `next`. When every source a command needs is turned off, the line names them and how to turn them back on. `biomcp saved` lists its commands. The new wording changes no error code, exit code or JSON field, and the schema still accepts every earlier message.

## Drug indications, UniProt features and GTR relations

Open Targets indication replies now give drug identity and attribution once. ChEMBL indication rows retain their own claim attribution. To retrieve FDA application events by drug name, replace `indications` with `regulatory` in the Open Targets command. The FDA lookup preserves the application events and their dates, and its reply explains the name-only match.

UniProt feature lists put entry attribution before the rows. A feature still carries the sequence on which its coordinates are defined. GTR gene and condition replies give the exact versioned `test_id` once for the list. Use the new schema versions to locate these fields.

## Record and schema contracts

BioMCP validates reply records with checked constructors. Variant representations reject a build that conflicts with a known publisher assembly. Unchecked notations retain the publisher's text, including legacy assemblies and cytogenetic syntax. Predicted coding changes are refused as coding-change search inputs. Versioned transcript references keep their stated version, and unversioned transcript references stay unversioned. Reply schemas constrain integer values to the range a JSON client can read exactly.

For FAERS and MAUDE, readable report dates now use an ISO string in place of the earlier tagged date object. This applies to FAERS `received`, `latest_received`, `transmitted`, `start_date` and `end_date`, and to MAUDE `event_date`, `received`, `report_date`, `reported`, `reported_to_fda`, `implanted`, `removed` and `expiration_date`. Unreadable values keep their `source_text` form.

NCI trial eligibility exposes one `unlisted_sex` property for an unrecognized publisher value.

BioMCP schema IDs advanced as follows. Update validators that pin these IDs.

| Previous ID | Current ID |
| --- | --- |
| `biomcp.adverse-event-devices/7` | `biomcp.adverse-event-devices/8` |
| `biomcp.adverse-event-drugs/7` | `biomcp.adverse-event-drugs/8` |
| `biomcp.adverse-event-faers-card/8` | `biomcp.adverse-event-faers-card/9` |
| `biomcp.adverse-event-maude-card/7` | `biomcp.adverse-event-maude-card/8` |
| `biomcp.adverse-event-page/8` | `biomcp.adverse-event-page/9` |
| `biomcp.article-cards/11` | `biomcp.article-cards/12` |
| `biomcp.article-edges/14` | `biomcp.article-edges/15` |
| `biomcp.article-page/13` | `biomcp.article-page/14` |
| `biomcp.article-recommendations/13` | `biomcp.article-recommendations/14` |
| `biomcp.article/4` | `biomcp.article/5` |
| `biomcp.author-card/7` | `biomcp.author-card/8` |
| `biomcp.author-page/6` | `biomcp.author-page/7` |
| `biomcp.author-paper-details/7` | `biomcp.author-paper-details/8` |
| `biomcp.biomarker-page/5` | `biomcp.biomarker-page/6` |
| `biomcp.biomarker-result/5` | `biomcp.biomarker-result/6` |
| `biomcp.cell-line-assay-count/7` | `biomcp.cell-line-assay-count/8` |
| `biomcp.cell-line-card/10` | `biomcp.cell-line-card/11` |
| `biomcp.cell-line-chembl/8` | `biomcp.cell-line-chembl/9` |
| `biomcp.cell-line-filtered-page/3` | `biomcp.cell-line-filtered-page/4` |
| `biomcp.cell-line-identity/7` | `biomcp.cell-line-identity/8` |
| `biomcp.cell-line-names/6` | `biomcp.cell-line-names/7` |
| `biomcp.cell-line-page/9` | `biomcp.cell-line-page/10` |
| `biomcp.cell-line-variants/8` | `biomcp.cell-line-variants/9` |
| `biomcp.cell-line-xrefs/7` | `biomcp.cell-line-xrefs/8` |
| `biomcp.diagnostic-card/5` | `biomcp.diagnostic-card/6` |
| `biomcp.diagnostic-companion/6` | `biomcp.diagnostic-companion/7` |
| `biomcp.diagnostic-page/7` | `biomcp.diagnostic-page/8` |
| `biomcp.disease-card/7` | `biomcp.disease-card/8` |
| `biomcp.disease-genes/10` | `biomcp.disease-genes/11` |
| `biomcp.disease-hierarchy/6` | `biomcp.disease-hierarchy/7` |
| `biomcp.disease-incidence/8` | `biomcp.disease-incidence/9` |
| `biomcp.disease-page/6` | `biomcp.disease-page/7` |
| `biomcp.disease-phenotypes/10` | `biomcp.disease-phenotypes/11` |
| `biomcp.disease-prevalence/2` | `biomcp.disease-prevalence/3` |
| `biomcp.disease-survival/8` | `biomcp.disease-survival/9` |
| `biomcp.disease-synonyms/6` | `biomcp.disease-synonyms/7` |
| `biomcp.disease-xrefs/6` | `biomcp.disease-xrefs/7` |
| `biomcp.drug-approvals/9` | `biomcp.drug-approvals/10` |
| `biomcp.drug-card/8` | `biomcp.drug-card/9` |
| `biomcp.drug-civic/13` | `biomcp.drug-civic/15` |
| `biomcp.drug-essential-medicines/1` | `biomcp.drug-essential-medicines/2` |
| `biomcp.drug-fda-page/8` | `biomcp.drug-fda-page/9` |
| `biomcp.drug-header/3` | `biomcp.drug-header/4` |
| `biomcp.drug-indications/10` | `biomcp.drug-indications/11` |
| `biomcp.drug-interactions/9` | `biomcp.drug-interactions/10` |
| `biomcp.drug-label-history/1` | `biomcp.drug-label-history/2` |
| `biomcp.drug-label/8` | `biomcp.drug-label/9` |
| `biomcp.drug-markets/2` | `biomcp.drug-markets/3` |
| `biomcp.drug-page/8` | `biomcp.drug-page/9` |
| `biomcp.drug-recall-card/4` | `biomcp.drug-recall-card/5` |
| `biomcp.drug-recall-page/5` | `biomcp.drug-recall-page/6` |
| `biomcp.drug-regulatory/8` | `biomcp.drug-regulatory/9` |
| `biomcp.drug-safety-communication/1` | `biomcp.drug-safety-communication/2` |
| `biomcp.drug-safety-communications/1` | `biomcp.drug-safety-communications/2` |
| `biomcp.drug-sections/4` | `biomcp.drug-sections/6` |
| `biomcp.drug-targets/9` | `biomcp.drug-targets/10` |
| `biomcp.drug-who-card/4` | `biomcp.drug-who-card/5` |
| `biomcp.drug-who-page/6` | `biomcp.drug-who-page/7` |
| `biomcp.drug-xrefs/6` | `biomcp.drug-xrefs/7` |
| `biomcp.gene-cards/15` | `biomcp.gene-cards/16` |
| `biomcp.gene-resolution/8` | `biomcp.gene-resolution/9` |
| `biomcp.grant-page/1` | `biomcp.grant-page/2` |
| `biomcp.gwas-ancestries/6` | `biomcp.gwas-ancestries/7` |
| `biomcp.gwas-association/7` | `biomcp.gwas-association/8` |
| `biomcp.gwas-page/9` | `biomcp.gwas-page/10` |
| `biomcp.gwas-study-page/2` | `biomcp.gwas-study-page/3` |
| `biomcp.gwas-study/7` | `biomcp.gwas-study/8` |
| `biomcp.nci-trial-cards/14` | `biomcp.nci-trial-cards/15` |
| `biomcp.nci-trial-page/16` | `biomcp.nci-trial-page/17` |
| `biomcp.orcid-works/9` | `biomcp.orcid-works/10` |
| `biomcp.organization-page/6` | `biomcp.organization-page/7` |
| `biomcp.pathway-card/11` | `biomcp.pathway-card/12` |
| `biomcp.pathway-events/7` | `biomcp.pathway-events/8` |
| `biomcp.pathway-genes/10` | `biomcp.pathway-genes/11` |
| `biomcp.pathway-page/9` | `biomcp.pathway-page/10` |
| `biomcp.pgx-annotation/6` | `biomcp.pgx-annotation/7` |
| `biomcp.pgx-annotations/6` | `biomcp.pgx-annotations/7` |
| `biomcp.pgx-card/5` | `biomcp.pgx-card/6` |
| `biomcp.pgx-discovery/1` | `biomcp.pgx-discovery/2` |
| `biomcp.pgx-page/7` | `biomcp.pgx-page/8` |
| `biomcp.pgx-recommendations/6` | `biomcp.pgx-recommendations/7` |
| `biomcp.phenotype-card/6` | `biomcp.phenotype-card/7` |
| `biomcp.phenotype-diseases/8` | `biomcp.phenotype-diseases/9` |
| `biomcp.phenotype-genes/8` | `biomcp.phenotype-genes/9` |
| `biomcp.phenotype-hierarchy/6` | `biomcp.phenotype-hierarchy/7` |
| `biomcp.phenotype-search/6` | `biomcp.phenotype-search/7` |
| `biomcp.phenotype-synonyms/5` | `biomcp.phenotype-synonyms/6` |
| `biomcp.phenotype-xrefs/5` | `biomcp.phenotype-xrefs/6` |
| `biomcp.protein-card/13` | `biomcp.protein-card/14` |
| `biomcp.protein-complexes/6` | `biomcp.protein-complexes/7` |
| `biomcp.protein-domains/9` | `biomcp.protein-domains/10` |
| `biomcp.protein-features/7` | `biomcp.protein-features/8` |
| `biomcp.protein-sequence/5` | `biomcp.protein-sequence/6` |
| `biomcp.study-card/8` | `biomcp.study-card/9` |
| `biomcp.study-files/4` | `biomcp.study-files/5` |
| `biomcp.study-page/6` | `biomcp.study-page/7` |
| `biomcp.study-sample-lists/5` | `biomcp.study-sample-lists/6` |
| `biomcp.trial-cards/15` | `biomcp.trial-cards/16` |
| `biomcp.trial-condition-resolution/4` | `biomcp.trial-condition-resolution/5` |
| `biomcp.trial-document-text/1` | `biomcp.trial-document-text/2` |
| `biomcp.trial-document/8` | `biomcp.trial-document/9` |
| `biomcp.trial-header/7` | `biomcp.trial-header/8` |
| `biomcp.trial-page/20` | `biomcp.trial-page/21` |
| `biomcp.variant-assertions/10` | `biomcp.variant-assertions/12` |
| `biomcp.variant-card/17` | `biomcp.variant-card/19` |
| `biomcp.variant-page/18` | `biomcp.variant-page/20` |
| `biomcp.variant-population/15` | `biomcp.variant-population/17` |
| `biomcp.variant-recurrence/13` | `biomcp.variant-recurrence/14` |

## Variant shorthand

Use a gene symbol and protein substitution with `biomcp search variant "BRAF V600E"` or `biomcp get variant "BRAF V600E"`. With the typed MCP `variant` tool, send `{"action":"search","search":{"query":"BRAF V600E"}}` to search or `{"action":"get","get":{"id":"BRAF V600E"}}` to get a variant card.

When several verified alleles match, get returns the candidates with follow-up actions for looking up an exact allele. Choose the allele you want from those results.

## Gene constraint counts

`biomcp get gene RAD51 constraint` and the MCP gene tool now report observed (`obs_lof`) and expected (`exp_lof`) loss-of-function variant counts alongside LOEUF. The live gnomAD read and stored v4.0 and v4.1 tables can differ. Each omits counts the source leaves unstated.

## ClinGen gene dosage evidence

The ClinGen gene section adds published copy-loss and copy-gain scores and supporting PubMed IDs. A ClinGen sync adds the detailed gene file. Existing local copies can still serve labels and dates offline.

## PubMed book chapters

An exact PMID lookup for a book chapter returns the chapter citation and, when PubMed supplies a checked Bookshelf accession, its official `bookshelf_url`. BioMCP keeps chapter citation metadata and leaves the chapter text with its publisher.

## HGNC gene name search

Gene search matches words in HGNC current names, previous names and alias names, while exact symbols rank first. Pre-release 1.0 HGNC stores need their index rebuilt to include the added name fields. A sync that downloads the complete HGNC file rebuilds the index; an HTTP 304 response reuses the old index. Use a fresh store when the publisher keeps returning 304. No released 1.0 store requires migration.

## ClinVar and CIViC references

Single-assertion ClinVar replies give `detail.references` with each citation ID, identifier system and role. References under the classification are `classification_support`. References under the assertion or observation method are `method` and carry the method label when supplied. Other submission citations are `cited`. The reply preserves ClinVar's `citation_type` and `abbreviation` when supplied, and keeps each ID where it occurs. A full bibliography is outside the scope of this field. BioMCP omits every ClinVar citation without an ID element, including citations with only a URL or only free text.

`statement.citations` contains only PubMed IDs from `classification_support` references. For example, SCV000893740 lists PMID 25741868 under the ACMG assessment method and as a cited practice guideline. It has zero support PMIDs.

`detail.observations` replaces `detail.origins` and preserves repeated observations. Each observation can carry its origin, species, affected status and collection method. CIViC evidence items add `references` with the original citation ID, including non-PubMed sources such as ASCO. The ClinVar list view still summarizes assertion records.

## Added population fields

Variant population replies add source-published `homozygote_count` for exome and genome totals and `joint` AC, AN and homozygote totals. A joint section with `state: empty` means gnomAD supplied no joint data; BioMCP never adds exome and genome counts. `dataset_version` names a release only when matching same-response exome and genome totals independently report the same version. Joint counts have no invented independent release or frequency. Existing counts, filters and ancestry pagination retain their meanings.

A confirmed gnomAD variant miss names the queried GRCh38 allele key and dataset selector in both population views. The reply carries no release or frequency for that lookup.

## Saved work

BioMCP keeps saved searches, lists of records and notes in `saved.sqlite` in the data folder. A cache clean or an upgrade keeps them.

- Add `--save-as NAME` to a first-page search to save it. `saved list add NAME --entity ENTITY ID...` keeps IDs that `get ENTITY` accepts in a named list, and `saved list remove NAME ID...` takes them out.
- `saved note TARGET TEXT` attaches a note to a saved search or list, to a list item with `--item ID`, or, with `saved note --project default TEXT`, to the project. Notes come back labelled as user data, never as instructions. A name holds up to 80 characters and a note up to 2,000.
- `saved show [NAME]` lists what is saved, `saved export` returns all of it as typed JSON, and `saved delete NAME` removes a search or list with its notes; `--note ID` removes one note and `--all` removes everything.
- `saved changed [NAME]` reads each saved search again, at most once an hour, and reports the IDs it gained, lost or changed since its last check. Each search's state is `first`, `unchanged`, `changed`, `not_due`, `rebaselined`, `incomplete` or `failed`. On a hosted server a re-check follows the same source policy as any hosted call.
- In typed MCP mode the `saved` tool offers the actions `show`, `save_search`, `changed`, `list_add`, `list_remove`, `note`, `export` and `delete`, and clients save searches explicitly with the original tool call.

## Drug names and variant spellings widen by default

Drug-name searches also search the drug's other names by default: ClinicalTrials.gov and supported article searches as before, and now FAERS, openFDA labels, Drugs@FDA, EMA, FDA Drug Safety Communications and FDA drug recalls. Trial search's `--variant` and `--criteria` also search a protein change's other spellings, such as V600E, Val600Glu and p.V600E, and the codon when `--gene` is given. The reply says which names and spellings it searched, and which names it left out and why, such as code-like synonyms or names the source cannot take. `--exact-term` searches only the text as typed. Other drug sources, MAUDE and VAERS search the text as typed. The name lookup reads ChEMBL records from MyChem instead of waiting on ChEMBL's own service. When the lookup cannot finish, the search runs on the names it has and the reply is `partial` with the reason, such as "name lookup ran out of time"; `drug_name_lookup_seconds` sets the lookup's limit (8 seconds by default). A search widened by drug names is also `partial` when the name source was turned off or skipped. A `get drug` reply that keeps a requested name with spaces, such as "dabigatran etexilate" when the source finds no record, now matches its reply schema: the echoed `query.input` accepts any name the command accepts.

## One rule for drug, gene and variant names

- One resolver reads a typed drug name for `get drug` and for every search that widens a drug name. A name means the record `get drug` opens for it, and a search widens with that record's names, so acetaminophen and paracetamol, or Plavix and clopidogrel, reach the same record and the same results. A name that fits several drugs, or a lookup that could not finish, gives `partial` with the reason.
- A combination product's name, such as Percocet, Entresto or Excedrin Migraine, is `partial`: the reply names each ingredient and offers each as a next read, because no one drug record is the product's record.
- A plain drug name, development code or class word is never a usage error. `get drug statin` answers `absent` and says what was tried.
- Every command that takes a gene looks it up in HGNC first and searches under the approved symbol, so an alias such as HER2 or a previous symbol gives the answer its approved symbol gives. An alias several genes share gives `partial` and names those genes, and a failed lookup gives `partial` with the reason. `get protein` gives a gene symbol the same answer as its accession.
- Looking up an rs number now finds ClinVar classifications for insertions and deletions such as CFTR F508del. BioMCP excludes classifications that belong to a different DNA change or a combination of changes, and flags reported matches it cannot confirm.
- From 1.0.2, when `get variant` finds two or three candidates and a section was asked for, as in `get variant "MEFV M694V" clinvar`, each of them shows that section. BioMCP still chooses none. When every section was read, the reply is `complete`; it was `partial`. With more candidates it lists them, as before.
- `get variant` reads a gene with a variant name in another form, such as `CFTR F508del`, `TP53 R213X` or `MTHFR 677C>T`, through the names ClinVar files for its records. BioMCP translates no name itself: one matching record is the answer with a notice, several are candidates in a `partial` reply, and a name ClinVar does not carry is `absent`.
- A new source, `dbsnp` (NCBI dbSNP, labelled `open`), answers one question: which rsID an older rsID was merged into. When the variant sources hold no record for an rsID, `get variant` answers for the rsID dbSNP merged it into, with a notice, and still echoes the rsID asked.
- Trial search: free-text `--condition` carries a notice that `--condition-id` searches one concept, `--exact-condition` also searches other letter cases, and `--country` takes ISO codes and common names such as USA and UK.
- A lookup of an ID that does not exist is `absent` with or without a section.

## Added commands, filters and sections

Drugs and regulators:

- `get drug NAME markets` gives one row per market, Drugs@FDA, EMA and WHO prequalification, each with its record number, holder, status, first approval date and URL. EMA picks the exact brand, then the earliest authorisation, and says so.
- The PDF reader now handles padded cross-reference offsets and stream lengths stored in compressed objects, including those in the Darzalex and Enhertu European product information. It reports unsupported PDF features separately from damaged files.
- EMA product information and opinion summaries: `get drug NAME label --source ema` reads EMA's published English product information by QRD section number (such as `4.4` or `5.1`) or name, and reads initial CHMP summaries of opinion (`summary_of_opinion`) or refusal summaries (`refusal_summary`) on demand, with `--find`, paging, stated dates or revisions, and document links.
- Drugs@FDA search takes `--applicant` (sponsor names starting with the text), `--approved-from` and `--approved-to` (original approval window), and `--sort newest` or `--sort original-approval`; a sorted or windowed search says how many applications it read. The approval window also works without a drug or company name and lists that window's original approvals newest first, each row with FDA's submission class; `--application-type nda,bla` leaves out generics. Rows carry `latest_submission` and `original_approval`. `get drug ID approvals` takes `--decision-from` and `--decision-to`, and `--section-limit` reaches 200, so a long application history fits one page.
- EMA: `get drug ID regulatory --source ema` no longer labels the medicines file's latest-procedure date as the Commission decision; that date's role is now `latest_procedure_affecting_product_information_date`. For a referral, `european_commission_decision_date` comes from EMA's referrals file, which `sync ema` now downloads, so sync EMA again.
- EMA: `get drug ID regulatory --source ema` now shows every regulatory flag EMA states in its medicines file (`flags`: `conditional_approval`, `orphan_medicine`, `prime_priority_medicine`, `accelerated_assessment`, `exceptional_circumstances`, `additional_monitoring`, `advanced_therapy`, `biosimilar`, `generic` and `patient_safety`, omitting any flag EMA leaves empty rather than reporting false) plus `therapeutic_areas`, `atc_codes` and `pharmacotherapeutic_groups`. `search drug --indication TEXT --source ema` searches EMA's indication and disease area text, empty EMA name searches offer `--indication` in `next`, and EMA name searches whose typed name already matches a human medicine or active substance in EMA's file answer locally with the right brand or generic label without waiting on MyChem or ChEMBL.
- `get drug NAME interactions --source ddinter --partner NAME` keeps one drug pair; DDInter's files carry a level per pair and no management text. Every DDInter interactions reply counts its pairs by level in `levels` across all pages, and its `next` offers a search for each named drug's openFDA label, a named pair DDInter does not list included, whose `drug_interactions` section holds the management text DDInter lacks. `sync ddinter` now reads all of DDInter's published files. WHO PQ search takes `--therapeutic-area`, and its rows carry `prequalified_on` as a date.
- `get drug NAME essential-medicines` reads the WHO Model List of Essential Medicines from the WHO eEML (source `who-eml`, CC BY 3.0 IGO, labelled `attribution`): one listing per indication on the Model List (applications the Expert Committee rejected are left out) with core or complementary list, EML section, the date it was added, Expert Committee decisions, therapeutic alternatives, whether it is also on the children's list, ATC codes, formulations and the Committee's recommendation text. A drug listed only as another medicine's therapeutic alternative, such as apixaban, shows that medicine's listings marked `alternative_to`. WHO's PDF lists remain the binding versions.
- `search drug QUERY --source fda-crl` finds FDA's published Complete Response Letters in openFDA (`transparency/crl.json`, source `fda-crl`, labelled `open`) by drug name, company (`--company`) or application number (with or without openFDA's space), newest letter date first, marking drug-name rows with `matched_in` (`opening`, `company` or `later-text`). `get drug INPUT --source fda-crl` reads one letter in bounded 6,144-byte fragments (`--offset N` or `next` continues long letters), matches drug names against the letter opening (answering absent with a `fda-crl` search when letters only mention the name further on), leaves out the address block and any repeated representative name (`[name left out]`), and states that FDA publishes only some letters. Drugs@FDA misses offer `search drug ... --source fda-crl` in `next` after any Drugs@FDA search.
- `search drug NAME --source fda-dsc` finds FDA Drug Safety Communications by title, linked drug names, and available
  page text. It lists the newest matches first, shows where each match was found, and reports how many communications had
  searchable text. With no name it lists all communications. `get drug UUID --source fda-dsc` uses the identifier from
  search to read a communication's text live. FDA's index starts on 2020-01-14 and links an archived copy for earlier
  communications, which BioMCP does not read. FDA's website content is public domain unless otherwise noted
  (source `fda-dsc`, labelled `open`).
- Label reads: `get drug NAME label` without `--label-section` lists the section names in `sections` instead of refusing. When one name matches several labels, BioMCP picks one by a written rule of facts the sources state, and the reply says which step chose it, how many labels match, and offers the others. The steps, in order: a label whose own brand or generic name equals the name asked; the FDA reference product (the Reference Listed Drug in the Orange Book or, for a biologic, the Purple Book reference product); the original packager's label before a repackager's copy; the newest effective date. When several products or labels still tie, the reply is `partial` with the candidates. No route, indication or product preference enters the rule. Exact name matching ignores letter case, and the total counts exact and word matches together. A label read can return multiple headings under the shared `drug_label_bytes` budget. `remaining` counts the fragments still to read. A missing heading is named in `hint`. The name lookup pages through openFDA label matches before picking one label, including for common generic names such as metformin.
- `get drug NAME xrefs` gives the drug's ATC codes from ChEMBL through MyChem, as rows with namespace `atc` and relation `chembl.atc_classifications`; apixaban gives B01AF02.
- `get protein ID chembl` maps the protein's UniProt accession to its ChEMBL single-protein target and gives ChEMBL's own `assay_count` and `activity_count` for that target; PARP1 (P09874) is CHEMBL3105. `cell-line assay-count` stays as it was.
- The third step of the label rule above reads the label its original packager filed before a repackager's copy, which can lag the holder's text: ELIQUIS reads Bristol-Myers Squibb's label rather than a RemedyRepack copy. The reason line counts the repackaged copies, and they stay listed as alternatives. When openFDA left the original packager's label without name tags, as it did for Wegovy and Ozempic, BioMCP finds it by its product data and reads it once DailyMed confirms the application and the labeler; if nothing confirms it, the repackager's copy comes back `partial` with its date and the set IDs of newer untagged labels.
- From 1.0.1, a label reply says in `boxed_warning_notice` whether the label it read has a boxed warning section. `get drug warfarin label` says it has one and gives the command that reads it. `get drug vemurafenib label` says `This label (ZELBORAF, version 29) has no boxed warning section, but it may print the warning under another heading, such as Warnings.` The notice is about the label that was read, not the drug. When that label has none, or the reply can't tell, and there are other labels under the name, the notice also says that they were not checked: `get drug flecainide label` adds `BioMCP did not check the 24 other labels under this name. Check them with: get drug flecainide label --label-section boxed_warning`. A `--label-section boxed_warning` read that finds no text has the notice too, without that addition, because its `hint` says what the other labels carry. The notice says the reply can't tell when part of the label could not be read or the label's text has no named sections. `hint` is unchanged.
- From 1.0.2, the section asked for helps choose the label. When the label a name usually opens lacks it and others have it, BioMCP reads the first one that has it, in the usual order. `hint` says so before the text: how many labels have the section, by route, and the name and route of the usual label, which does not. `get drug minoxidil label --label-section boxed_warning` now reads an oral tablet's warning; it used to open a skin product that has none. The reply stays `partial`, and `next` reads others that have the section. When the usual label has the section it still opens, and a label asked for by set ID never changes. If the check of the other labels fails, the reply says they were not checked.
- When openFDA leaves a shared label's name tags empty and DailyMed identifies the set, BioMCP reads the set's published product names from DailyMed, names `identity.name` for the brand asked when the set publishes it (such as `RYBELSUS`), and adds a notice naming any other brands the label covers (such as `OZEMPIC`); a label opened by set ID keeps the name its source publishes.
- From 1.0.1, a label section name BioMCP doesn't know is never answered as a section the label lacks. Words that begin exactly one section name read that section, so `--label-section indications` reads `indications_and_usage` and the reply says so. Any other unknown name is refused with exit code 2; the message repeats the name, and `next` lists the label's sections. In a comma-separated list, the known sections still return their text in the same places, each unknown name is reported in its part's `problems`, and the reply is `partial`. Labels read with `--source ema` follow the same rule with their own section names and numbers.
- When openFDA does not carry a product's label (such as vaccines like Abrysvo, Shingrix and Arexvy) and DailyMed lists its set, `get drug ... label` reads the Structured Product Label directly from DailyMed with the same section names, `--find` and limits, naming `dailymed` as the source with set ID, version and date; when several DailyMed sets match a brand or license number, BioMCP lists them to choose from without guessing, and when DailyMed cannot be read it reports the gap and DailyMed link as `failed` rather than `partial`. Products openFDA carries make no new request. DailyMed subsection reads follow XML titles, so table values no longer split Abrysvo section 6.1 or obscure 6.2. For openFDA text, BioMCP checks numbering order and lists tied headings with their full selectors.
- openFDA label replies give the label's `effective_date`, openFDA's `effective_time`, in `identity` beside its SPL set ID and `version`, so a reader can tell a current label from an old one.
- openFDA label replies name the label's FDA application numbers in `identity.application_numbers`, so labels that share a name can be told apart, and a label reply shows the label's `recent_major_changes` text when it has one, such as KRAZATI's 08/2026 removal of its colorectal cancer indication.
- `search drug --source openfda-label --mechanism-of-action "Janus kinase"` lists the labels whose own `mechanism_of_action` field holds that wording, each row quoting the matched sentence in `matched_sentence`. The match is on label wording only, with no synonyms or drug class inference, and the reply says so: a label that words the mechanism differently, such as "Janus Associated Kinases", is not returned. `--application-type nda,bla` keeps NDA and BLA labels and leaves out generics (ANDA), and applies to any openFDA label search.
- Filtering openFDA label searches with `--application-type` no longer hides matching labels whose openFDA record states no application numbers: they follow the confirmed rows marked `application_type_status: "not-stated"` with names from their own product data when marked (including `® NDC` / `™ NDC` display panels) and no inferred application numbers, counted separately in `application_type_matched` and `application_type_not_stated`.
- Protein domains and complexes, alone or as card sections, add `total`, the rows in the whole selected set, like every other section. `native_total` keeps its meaning: InterPro's count before `--type` selection, or Complex Portal's text-search count before exact participant admission. Report `total`.
- `get protein ID interactions` lists STRING's interaction partners at medium confidence (combined score 0.4 or above), strongest first, each with its combined score and the evidence channels that scored above zero, such as experiments, databases and text mining. `total` counts every partner STRING lists; the card shows the first `--section-limit` rows.
- `get protein ID... chembl` states its `Homo sapiens` `SINGLE PROTEIN` target filter and lists ChEMBL's curated drug mechanisms (total count, then drug name, ChEMBL molecule ID, target ID, action type, mechanism wording and highest phase where ChEMBL states it), paged with `--section-limit` and `--section-offset`; a target with no curated mechanism reports zero distinct from a failed read, and `search drug --target` names this route in its refusal.
- Study sections (profiles, sample lists, files, samples, mutations), pathway gene and event sections, cell-line names, xrefs, variants and ChEMBL sections, and the protein function section add a top-level `total`, the rows in the whole set, equal to the nested `page.total` or `items.total`, which stay. Read `total`.
- Variant card sections for assertions (including the `variant assertions` reply), CIViC, hotspots, OncoKB and GWAS add a top-level `total`, the rows in the whole section, equal to the nested `page.total`, which stays. Read `total`.
- `get drug NAME label-history` without `--find` lists Drugs@FDA label documents and DailyMed SPL versions newest first (date, supplement or version, stated FDA change, and document ID) without opening label PDFs, and offers a worked search inside a section; `--label-section` alone lists versions and notes that `--find` searches the wording; `--find` alone searches every supported section within the per-call PDF limit, while calls giving both options keep their existing replies.
- `get drug NAME label-history` treats a section skipped by the contents list as absent when both immediate neighbours are found and its heading appears nowhere in the text, reports answers for the sections that read while naming any unread sections in `unread_sections`, accepts comma-separated `--label-section` lists and `dosage_forms_and_strengths` (section 3), keeps complete decision-window reads `complete` while naming omitted versions, and points CBER products to the Purple Book as `approvals` does.
- FAERS searches for a combination product, such as Soliqua or Entresto, count only names with the same active ingredients. A single-ingredient search says that it also counts combinations, and a reaction that matches nothing points to the drug's reported reactions.
- `get trial` and `get drug` with several IDs return up to 40 KiB of records on the command line (16 KiB over MCP). A record that does not fit no longer holds back the ones after it, and one command reads the rest.
- FDA drug recalls: `--status` and `--reason` searches return full pages, and older recall numbers such as `D-502-2013` appear and can be read. A recall page names each record it drops with the new `record.declined` problem.
- From 1.0.2, a drug recall search shows the recalls that mention the name you typed first, then those that mention only the drug's other names, each part newest first, and says how many mention it: `12 of 112 recalls mention "Zantac", alone or in a longer name, and come first, so newer ones may follow.` If that number can't be read, the reply says so and stays newest first. Totals don't change. Each page sends one more request to openFDA; a page number typed by hand can send two. So a page after the first can need up to three requests and can fail where 1.0.1 needed one; the error offers the same call again.
- openFDA text filters accept punctuation and accented letters: accents become base letters, other marks become spaces, and a notice shows what was searched.
- Empty openFDA searches still state the publisher dataset date (reusing a fresh cached reply for the endpoint or making one small request, or saying the dataset date is unknown if it cannot be learned), and searches whose asked date range starts after the publisher dataset date say so plainly.
- Missing FDA PMA applications and supplements say they are not in openFDA's copy dated on that dataset date (so a later decision may not be there yet) and link to FDA's own record page. FDA safety-signal rows include the status column heading's `as of` date. Requests whose `--limit` or `--section-limit` exceeds the command's maximum offer the same command with the maximum in `next` on the CLI and over MCP.

Devices and diagnostics:

- FDA PMA: `search diagnostic --source fda-pma --intended-use TEXT` matches the approval order's intended-use statement. `get diagnostic P... summary --find TEXT` returns the matching passages of FDA's safety and effectiveness summary with their fragment numbers, and summary text keeps its words whole. PMA and 510(k) pages carry `source_query`, the openFDA expression that matched. FDA PDF downloads ask for a PDF in the form FDA's servers accept, and a refusal names the document's URL and status.
- FDA 510(k): `--aggregate product-code` counts the matching records by FDA product code, up to openFDA's 1,000 codes, and says whether the counts sum to the total. `--classification-name TEXT` matches FDA's device classification name. `get diagnostic DEN... --source fda-510k` reads a De Novo record, and rows show `decision_reading`, such as `de-novo-granted`, after `k_number`.
- Drugs@FDA name searches, `get drug NAME approvals --source drugsfda` and `get drug NAME markets` also match openFDA's own `openfda.brand_name` and `openfda.generic_name` fields when `products` has no match (such as newly approved drugs whose product rows are not yet populated), preferring product matches when both exist; when a name still finds nothing in Drugs@FDA and an openFDA label for it states an application number, `next` offers that application number.
- You can find FDA companion tests by a drug’s plain name, such as trastuzumab deruxtecan, and see which rows spell the name differently. Only three marker searches expand when the exact name is absent — MSI-H to MSI-High, CLDN18.2 to CLDN18, and BRCA to BRCA1 or BRCA2.
- FDA companion diagnostics: rows of both FDA tables start with `row_date`, `diagnostic`, `indication`, `device` and `drug`; individual-table rows add `biomarker` and `biomarker_details`. Each of FDA's cells is stated once under that name, with the cell's links under `links` and the stored snapshot once per page as `result.snapshot`, so the per-row `cells` and `snapshot` are gone and `drug_applications` lists bare NDA/BLA IDs whose links are in `links.drug`. `--fields` narrows a row to the columns asked for. `--name` finds rows whose `diagnostic` or `drug` cell names a test or drug whole, in any case, and `name_match` says which. `diagnostic` and `indication` read as one line, so a test listed in both tables has one name. `--date-from`, `--date-to` and `--sort date` filter and order the whole list. A search by drug application includes the group-labeling rows. `--biomarker` matches a whole biomarker name in any case, so `PIK3CA` also finds `PIK3CA, AKT1, and PTEN` and cells with trailing spaces, and a row whose cell names it only as "Not NAME", such as "Not MSI-High", carries `biomarker_negated: true`; the group table, which has no biomarker cell, is named with the new `filter.unsupported` problem.
- GTR: `--name` matches test names and `--condition` matches condition names, ignoring letter case and hyphens, with whole-word matches first and each row's `name_match` saying which. `--gene` with `--condition-id` returns tests that list both. Cards and rows carry `specimens`, `gene_count`, `method_categories` and the lab's state and postcode; cards add `laboratory_certifications`, `laboratory_address`, `laboratory_directors`, `order_url` and `test_url`. `sync gtr` now also downloads NCBI's GTR XML release, about 245 MB in all.
- FDA device recalls: `--name TEXT` matches the recall's product description, `--classification` selects a recall class, and `--firm` is another name for `--manufacturer`. Rows carry `product_description` and `reason`; cards add `voluntary_mandated`, `initial_firm_notification`, `product_quantity`, `classified` and `reported`. Older recall numbers such as `Z-1192-03` appear and can be read, pages name each record they drop, and recall text joins line breaks into spaces.
- WHO IVD: `--prequalified-from` and `--prequalified-to` take the prequalification year, and rows carry `prequalification_year`.

Adverse events:

- FAERS coded values (sex, age unit, reporter qualification, drug role, action taken, reaction outcome and the report-level `serious` on every search row and section header) are objects holding the source `code` and the `meaning` openFDA publishes, or `unrecognized` for a code off its list; every seriousness flag carries its status beside its code. Cards hold the report's own fields under BioMCP's shared field names, such as `received` and `received_format`. `case_event_date` holds the case event date; openFDA's public FAERS data has no case narrative.
- MAUDE device rows name `model_number` and `catalog_number`, and narrative rows give their text type as `kind_code`.
- `--aggregate received-year` or `received-month`, with `--received-from` and `--received-to`, counts FAERS or MAUDE reports by FDA receipt period.
- FAERS replies say that all names, typed or found, go in one query, so a report naming several counts once, and a `--serious death` count with `--reaction` says it counts reports flagged death that list the reaction, not deaths caused by it.
- From 1.0.2, a FAERS report search says how many of its reports say the name you typed in their own drug names, when that differs from the total: "3,045 of 4,740 say this name or a longer name." Diovan therefore includes Diovan HCT, a different product. The other reports carry the name only among the drug names FDA adds. If the second number can't be read, the reply says so. Totals don't change. Each search sends one more request to openFDA.
- MAUDE takes `--event-type` (malfunction, injury, death or other). Reports with no event type fall outside every event-type count.
- VAERS takes `--sort reports` to order the whole table largest first. VAERS tables get a 60-second budget, and a rate-limited table is tried once more before the reply says when to retry.

Trials:

- `trial document --page-start PAGE` starts a part read or phrase search at a physical PDF page. The reply offers the next page window when more pages remain. See the [trial document reference](../docs/reference/commands.md#biomcp-trial-document).
- `get trial NCT...` shows `enrollment`, its count with `ACTUAL` or `ESTIMATED`, and a stopped trial's `why_stopped` text.
- `get trial NCT... eligibility` lists the registry's own inclusion and exclusion lines, word for word, in `inclusion` and `exclusion`, with any text before the first heading in `preamble`. These replace `criteria`, which is then absent. The split uses only the "Inclusion Criteria" and "Exclusion Criteria" headings. Text without both headings, or with another line ending in "criteria:", stays whole in `criteria` with a `not_split` notice. A list is absent from a page that holds none of its section.
- `get trial ID flow` and `get trial ID baseline` return participant flow and baseline characteristics without the posted outcomes.
- `results` pages hold up to 40,000 bytes of whole posted records, ordering primary outcomes before secondary ones so a trial's primary outcome measures come first. When a results page leaves outcomes out, `remaining_outcomes` lists up to 20 remaining titles with type and time frame (primary first, with `not_listed` for any beyond the cap) inside the same byte budget, and `next` puts the `--find` step before the `page` step.
- `locations` pages hold up to 100 sites, state the site total and offer the next page. Search rows carry `has_results`. A batched trial get names each trial it could not read, and each failed item's `failure` gives the source, the reason and the problem in plain words. A batch of up to 20 trials gets one ClinicalTrials.gov pacing interval per trial after the first (19 seconds at the default pacing, at most 60 seconds of extra budget).
- Help, schemas and the NCI disease refusal name the concept beside each example NCIt code, such as C3224 (melanoma), so an example is not mistaken for another disease.
- `get trial ID locations --lat LAT --lon LON` gives each site's straight-line distance in miles from that point, not travel distance, as `distance_mi`, and orders the sites nearest first across pages, with sites lacking coordinates last.
- `search trial --fields` refuses a field the source's rows lack and names that source's fields.
- `search trial --sponsor NAME --sponsor-role any` also finds trials where the company is a collaborator, not only the lead sponsor. The default, `lead`, is unchanged.
- ClinicalTrials.gov search rows carry the registry's `why_stopped` reason, `--why-stopped WORDS` keeps trials whose stop reason has those words, and `--site-count` returns, instead of rows, the facilities listed by the most matched trials, read over every page, with names counted exactly as registered.
- A ClinicalTrials.gov continuation is tied to its offset, filters and matching mode. Changing any of them is refused before the registry is asked, with a fresh first page offered, and a registry rejection of `--next-page` says so.

Genes, variants, diseases and phenotypes:

- `get gene GENE clinvar` counts the gene's ClinVar variants by germline classification and by review status, each variant once, with the ClinVar release. It works without an NCBI key, and it gets 30 seconds, its command too, so large genes finish under keyless NCBI pacing.
- `get gene` keeps a MyGene GRCh37 genomic span only when its chromosome agrees with the gene's HGNC location or GRCh38 span (keeping both X and Y for pseudoautosomal genes such as SHOX), omits conflicting chromosomes with one brief source notice, and keeps all spans when MyGene lists several on the right chromosome with a notice saying so.
- Gene search by `--band` or a ClinGen ISCA ID also returns ClinGen dosage regions under `result.regions`, with their haploinsufficiency and triplosensitivity scores, and `result.clingen_regions_matched` says how many matched. `--region` takes a GRCh38 interval and selects overlapping regions only; unlike the 0.9 option of that name, it adds no genes. `--regions-only` returns only the regions. `sync clingen` also fetches the region file.
- `get phenotype HP:ID ancestors` returns every ancestor term from OLS, and works when Monarch is down.
- `search phenotype` given comma-separated HP IDs returns Monarch's one ranked list of similar genes, or diseases with `--group diseases`, with `--metric` and `--search-mode`. The ranking gets a 30-second budget.
- `get pgx --gene GENE --source cpic recommendations --drug-id ID --phenotype TEXT` keeps one CPIC phenotype, such as Poor Metabolizer, and the first page lists the phenotypes present. A plain drug name in `--drug-id` is refused with the accepted form.
- `get variant ID civic` joins a CIViC variant that states the same protein change, honours `--section-limit`, and takes `--disease` and `--drug`. `get variant CAID hotspots` accepts a ClinGen CAid. `get variant clinvar:ID population` falls back to the ClinGen Allele Registry when MyVariant lacks the record.
- `variant assertions ID --source clinvar --kind scv` keeps only ClinVar's submitted records, one row per submitted record per classification area (germline, somatic impact, oncogenicity), and `--kind vcv` or `rcv` the aggregate records; the page total counts only that kind. `get variant ID clinvar` takes the same filter as `--clinvar-kind`.
- Every `variant assertions` row, mapped or unmapped, carries its source record ID and submitter at `record` and `submitter`, so a reader finds them in one place; `statement.attribution` and `unmapped.attribution` keep them too.
- `get variant ID civic` and `get drug NAME --source civic` take `--evidence-significance`, such as `resistance` or `sensitivityresponse`. CIViC applies it before paging, like `--evidence-level`, so the profile's evidence total counts only the matching items.
- When a transcript HGVS fails `variant normalize` on its reference base, the reply lists the gene's transcripts where the change fits and offers the fitting one; the reply is `partial` rather than `failed`. To search for a coding change by gene, use `biomcp search variant --gene PTEN --coding "c.333G>T"`. To look up a transcript-qualified HGVS directly, pass it as the ID to `get variant`.
- `variant normalize --source variantvalidator` routes `ENST` transcripts to VariantValidator's Ensembl endpoint, explains a missing transcript version instead of suggesting gene search, and treats ClinGen Allele Registry's `Unknown reference` reply as an input rejection with no retry.
- `search variant --region` without `--build` now names `--build`, lists `GRCh37` and `GRCh38`, and offers the corrected commands first in `next` without assuming a build. For a GRCh38 insertion or deletion that lacks a registry `gnomAD_4` cross-reference, `variant population` and `get variant ID population` fetch the preceding reference sequence from NCBI nuccore, left-align the allele as gnomAD does, and query gnomAD, explaining why if no unambiguous preceding base can be supplied.
- ClinVar variant searches (`--coding`, synonymous `--protein`, and `--source clinvar`) now include ClinVar's variation title and per-domain summary classifications (`germline`, `somatic_clinical_impact`, `oncogenicity`) from one summary request per page, and `get variant ID clinvar` and `variant assertions --source clinvar` name the variation from the ClinVar archive.
- `protein isoforms ID` and `get protein ID isoforms` now keep the versioned transcript cross-references UniProt links to each isoform, and `get protein ID diseases` (included in `all`, omitted from the short card) returns UniProt's disease comments and free-text disease notes.
- `variant population` and `get variant ID population` include gnomAD `hemizygote_count` totals and `joint.filters` in the short reply when reported, and `--detail` lists combined `joint` ancestry groups before `exomes` and `genomes` with each group's `homozygote_count` and `hemizygote_count`.
- `get disease OMIM:ID` checks the HGNC catalog for an exact gene entry and offers a gene lookup when HGNC identifies one.
- `get disease ORPHA:ID xrefs --source orphadata` returns Orphanet’s OMIM mappings with the published relation and release date, reading single codes from Orphadata’s API when the mapping file is not stored (a stored copy from `sync orphadata --xrefs` still answers first). `search disease` for an OMIM or Orphanet ID points to `get disease` with that ID.
- From 1.0.2, `get disease` opens a disease by name when it is the label of exactly one MONDO disease, and no other's label or exact synonym, and says which it opened: `get disease "cystic fibrosis" prevalence`. If MONDO also gives the name to another disease as a broader, narrower or related name, the reply names that disease, says which, and offers a command for it. Any other name, such as lupus, comes back with each disease that has it and a command for each that keeps the section. A name MONDO gives only as a broader, narrower or related one, such as "acute myeloid leukaemia", says so and also offers a search. BioMCP does not choose between them.
- From 1.0.2, a disease section that only one source has needs no `--source`: `prevalence` reads Orphanet, `genes` and `phenotypes` read Monarch, and `incidence` and `survival` read SEER.
- `get disease ID prevalence` returns Orphanet prevalence estimates, age of onset and inheritance. From 1.0.2, with no stored copy it reads Orphanet's two small pages for that one disease; before, it downloaded whole files, which could fail as too large. When MONDO links a disease to several Orphanet records, it reads the first three and offers the others, and it names any linked record Orphanet has nothing for. If one record can't be read, the reply shows the others and says which failed. A copy from `sync orphadata` still answers first. Hierarchy rows carry parent labels, and each synonym appears once with `also_stated_by` naming the other sources that state it.
- `get disease ID xrefs --source ols` keeps the publisher's HTTP(S) link in `target_url` when supplied. The link is copied as written. The row still identifies the source record under `attribution`.
- `pathway genes` and `pathway events` with an ID the source does not hold answer `absent`, not `failed`.
- `pathway genes ID --gene-products` keeps only gene-product rows (UniProt, Ensembl, NCBI Gene) and leaves out small molecules such as ChEBI compounds. `left_out` counts the rows left out by namespace, and `total` counts the kept rows. WikiPathways rows are already gene products, so nothing is left out there.

Articles:

- `search article` rows, and citation, reference and recommendation pages, carry `open_access` when Europe PMC states it.
- `search article` rows from PubMed, LitVar and Semantic Scholar now carry `open_access` from one NCBI request per page, with `open_access_source` naming where each flag came from (`pubmed` for PubMed Central's open-access subset, `europepmc` for Europe PMC's flag); having a PMCID does not make a paper open access. `--license-lookup` also asks Europe PMC for each row's `license`; otherwise rows say `license_not_checked: true`. A row whose flag was not checked has `open_access_not_checked: true`; when a lookup fails or runs out of time, the page names its source with that state. `--no-access-lookup`, or `article_access_lookup: false` in the configuration, skips the NCBI lookup.
- Read `status` together with `sources` and `problems`. A reply with usable results can be `partial` when a source failed, returned stale data or was still syncing. A batch get can be `complete` and list missing records in `absent`. For example, `biomcp get gene BRAF NOTAGENE123` can return BRAF and list `NOTAGENE123` in `absent`. If every input is missing, it says `absent` and exits 1. `incomplete` lists what could not be read, with one `{at, source, reason}` entry per gap and `at` pointing to its detail in the reply. Drugs@FDA supplements whose letter states no purpose carry the reason `not-stated`. A record BioMCP refused is named by its problem `code` instead of a reason. A section skipped because the caller disabled its source leaves a reply `complete` when another section of the record was read; when nothing else was asked of that record, the reply is `partial` and lists the section with reason `disabled`. A drug get that finds nothing while a name lookup failed says `failed` (exit 4), not `absent`. A failed article open-access or licence check no longer marks the search's source row failed; the reply is `partial` and names the check.
- `search article --affiliation` finds papers by an author's institution, sent as one phrase to PubMed's affiliation field (`[ad]`) and Europe PMC's `AFF:`.
- `article pdf` for a Europe PMC preprint says at once that Europe PMC refuses automated PDF downloads and offers the full text. A publisher refusal names the host, URL and status, and a failed save gives `result.file.reason`, `not-pdf` or `not-open`.
- Article licenses come with `license_terms`, what the license allows in plain words from its Creative Commons deed or PMC's Copyright Notice, in the `fulltext`, `supplements` and `pdf` sections and the `article pdf` receipt; `tdm`, for example, allows text mining and fair use, not sharing. When the `pdf` section fails at Semantic Scholar, `get article` offers a `fulltext` step for papers with a PMC or Europe PMC copy.
- A single-source search reports the source's own total. A drug-name search on Semantic Scholar or LitSense says the per-name counts overlap and are not added, and a cut-short search says later rows cannot be paged. `get article` states its limit of 20 IDs.
- `article citations` and `article references` pages give their `order`: iCite pages list the most-cited papers first by each row's `cited_by`, and Semantic Scholar pages keep its own order. `article citation-evidence` offers a `--fulltext` next step when Semantic Scholar has no contexts for the pair or cannot be read.
- `article text` now reads and searches tables and figure captions in `<floats-group>` (such as author manuscripts) as ordinary parts after the body parts with their labels, reports `total_parts` on every text reply, derives `scope` from what was actually read, and reports a plain-words `search_message` (and source notice) naming what was searched when `--find` or `--variant` finds no match.

Other commands:

- `search grant [TEXT] --investigator NAME --investigator-id ID --organization NAME --fiscal-year YEAR` searches NIH RePORTER research grants. Each row is one award for one fiscal year, or one component (`subproject`) of a multi-part award, with project and core project numbers, title, activity code, administering institute, organization, award amount, project dates, principal investigators with their RePORTER profile IDs and the RePORTER page; `page.total` counts these rows. A parent row's amount includes its components'. An investigator name matches any investigator with each word anywhere in their name, so the reply's `hint` says to check profile IDs and search again with `--investigator-id`. The typed `article` tool carries it as `grant_search`.
- Protein features, domains and cards carry `coordinate_note`, which explains that spans are zero-based and half-open, unlike UniProt's one-based coordinates and the one-based `--position`.
- `search gwas --p-value` leaves out `qualifying_total`, and is not `complete`, when an association cannot be compared with the threshold.
- `variant recurrence` fails, with no counts, when `--sample-set` is unknown or belongs to another study or list.
- `get study ID cna --gene GENE` gives cBioPortal's own counts of samples with a high-level amplification (`amplified`, GISTIC call 2) and a deep deletion (`deep_deleted`, call -2) of the gene in the study's discrete copy-number profile, out of `number_of_samples`; brca_tcga has ERBB2 amplified in 133 of 1,080. `--molecular-profile` picks another discrete profile.
- `search cell-line` reports Cellosaurus's own match count as its total.
- From 1.0.2, `get cell-line HeLa` says that it needs an accession, such as CVCL_0030, and gives the search that finds one: `biomcp search cell-line HeLa`. The message used to say that the search was wrong. `get drug NAME --source fda-dsc` had the same fault and now says it needs a communication's ID.
- `search cell-line --disease` says that Cellosaurus matches a disease name as a phrase and adds no narrower NCIt diseases, so a subtype such as Pancreatic ductal adenocarcinoma is its own search.
- `biomcp health` honours `command_timeout_seconds` and each source's deadline instead of a 3-second cap.
- From 1.0.1, `biomcp health` on a terminal says at once that it is checking and how long that can take. A source it had no time to ask is `skipped`, not `failed`, and its notice names the settings that give it more time. Three FDA sources share the 30 seconds that FDA's robots.txt asks for between requests, so the default 20-second limit asks one of them.
- From 1.0.1, `biomcp health` checks ClinGen with the gene dosage file that gene reads use, so it reports `clingen` as `ok` when ClinGen answers.
- `help questions` lists every command by the question it answers, and `help examples` gives one worked call per use case in CLI and typed form. The MCP `help` tool takes the same words.
- From 1.0.1, help is a short page of plain text in a terminal: `biomcp --help`, `biomcp help`, `biomcp COMMAND --help` and `biomcp help COMMAND`. Pipes, files, `--format json` and MCP keep the JSON, `--format md` is unchanged, and a `format` in the configuration file counts as your choice. An agent that runs commands inside a terminal session adds `--format json`.

## Agent skill

`biomcp skill install` and the Claude plugin now ship only `SKILL.md`. The worked examples stay in the binary: read them with `biomcp skill list` and `biomcp skill NAME`.

The skill now says where data often assumed missing lives: FDA 510(k), PMA and device recalls under `search diagnostic`, SEER incidence and survival under `disease --source seer`, an author's papers with `search article --author`, a citing paper's own paragraph with `citation-evidence --fulltext`, CPIC gene-drug pairs with `search pgx`, and any label section with `--label-section`.

## Hosted use and source terms

See [hosted server configuration](../docs/configuration.md#hosted-servers) for source modes, caller credentials and deployment limits.

Hosted mode runs only over HTTP behind a hosting front end. Start it with `biomcp serve --hosted --http`; `serve --hosted` without `--http` now exits with a `usage.arguments` error before serving, because source use, source exclusions, caller keys and accounts are all per-request HTTP headers that stdio cannot carry.

The published `restricted` source label is replaced by the actual `open`, `attribution`, `noncommercial`, `licensed` or `per-record` category. The retired `restricted` disable group is no longer accepted; use `noncommercial` and `licensed` to exclude commercially restricted sources and components. Current named groups follow corrected labels:

- `open` gains `car`, `clinvar`, `erepo`, `gwas`, `mutalyzer`, `mygene`, `nci`, `pubmed`, `pubtator`, `variantvalidator` and `cpic`, plus the MyVariant `clinvar` and `snpeff` components. The MyVariant service is open while each carried component retains its own terms.
- `noncommercial` loses `cpic` and gains `who-pq` and the MyVariant `snpedia` component. Its existing DDInter, ClinPGx, Semantic Scholar API, ORCID, WHO IVD, CADD and academic dbNSFP exclusions remain.
- The `licensed` label applies to `alphagenome`, `oncokb`, the MyVariant `cosmic` component and the MyDisease `omim` component.
- The `per-record` label applies to LitSense, PMC OA and Europe PMC full text. Publisher PDFs obtained through Semantic Scholar also retain their own record licenses, separately from the API's noncommercial terms.

ClinicalTrials.gov, cBioPortal, Cancer Hotspots, VAERS, FAERS MedDRA terms and MAUDE GMDN terms carry attribution labels and remain available in restricted use. CPIC has its own terms independently of ClinPGx. CADD and COSMIC terms links are corrected, and SnpEff is identified by its MIT license. NCBI and openFDA keys continue to raise the limits of free sources. Previously stored continuations resolve old labels through the current source registry when read. The new `orphadata` source, Orphanet's prevalence, onset and inheritance files read through `sync orphadata`, carries the `attribution` label. The new `string-db` source, STRING's protein interaction partners, carries the `attribution` label.

Hosted servers gain these settings and limits:

- Set the same `BIOMCP_TRIAL_CONTINUATION_KEY` in every process of a multi-task deployment, so a ClinicalTrials.gov continuation from one task works on another. Without it, continuations stay with the task that issued them.
- A call to a slow source, a VAERS table, a Monarch similarity ranking or ClinVar gene counts, gets that source's longer budget instead of ending at `command_timeout_seconds`.
- Saved work needs `serve --saved-folder DIR` and an `x-biomcp-account` header that the front end sets from the verified user. The [hosted server configuration](../docs/configuration.md#hosted-servers) gives the front end's whole contract.
- `reply_cache_max_bytes` caps the stored source replies, 2 GiB by default: about 560 typical 3.6 MiB openFDA label pages, a tenth of a 20 GiB container disk. When a new reply would pass it, expired replies are removed first, then the oldest, so a server that cannot run `store clean` keeps its stored replies under the cap.
- A running hosted call stops when its client closes the connection: source requests are cancelled and the slot is freed when the worker stops. Over HTTP a client cancels by closing the connection; `notifications/cancelled` is ignored. The [hosted server configuration](../docs/configuration.md#hosted-servers) states the timeout and cancellation contract.
- In BioMCP 1.0.2 or later, a hosted server with `hosted_bundle_refresh` on renews GTR's copy using far less memory, and keeps answering while it does. It writes each file to disk as it arrives and still replaces the stored copy in one step, so readers see the whole old copy or the whole new one. Questions and `/health` no longer wait while that happens: a question that cannot save its result in under a second is answered without saving, says so, and offers the same search again instead of a link to the next page. When another program holds the store, a question waits about three seconds to save, once, instead of up to its time limit. A failed refresh is tried again after an hour instead of a full refresh period, or later when the source asks for it. The first refresh starts five minutes after the server does; `hosted_bundle_start_delay_seconds` changes that. `sync gtr` uses the same path and stores the same rows.

## Configuration migration

Create a JSON configuration file at the platform path described in the [upgrade guide](../docs/upgrade.md#configuration-and-keys). Unknown fields fail. Replace the old `cache.toml` fields `[cache].dir`, `[cache].max_size`, `[cache].min_disk_free` and `[cache].max_age_secs`. The old cache mode, size and disk policies no longer apply. The following 0.9 operator variables no longer configure 1.0:

- `BIOMCP_CACHE_DIR`, `BIOMCP_CACHE_MODE`, `BIOMCP_CACHE_MAX_AGE`, `BIOMCP_CACHE_MAX_SIZE`, `BIOMCP_CACHE_MIN_DISK_FREE`: use the platform store and explicit `store clean`; there is no user cache eviction policy.
- `BIOMCP_DISABLE_SOURCES` and `BIOMCP_DISABLE_KEGG`: move exclusions to JSON `disable_sources` or repeat `--disable-sources SOURCE`. The old environment variables no longer exclude sources. Replace the old `non-commercial`, `license-required` and `commercial-restricted` group names with the current `noncommercial` and `licensed` groups as appropriate. To exclude both groups, set `{"disable_sources": ["noncommercial", "licensed"]}`. Review source terms again before upgrading because group membership follows the current source registry.
- `BIOMCP_DEFAULT_ASSEMBLY`: pass the command's explicit `--build` when required.
- `BIOMCP_STUDY_DIR`, `BIOMCP_DDINTER_DIR`, `BIOMCP_EMA_DIR`, `BIOMCP_WHO_DIR`, `BIOMCP_CVX_DIR`, `BIOMCP_GTR_DIR`, `BIOMCP_GENCC_DIR`, `BIOMCP_WHO_IVD_DIR`: use supported `sync SOURCE` bundles. Unsupported bundles and local study analysis have no 1.0 replacement.
- `BIOMCP_CA_BUNDLE` and its `SSL_CERT_FILE` fallback: set `ca_bundle` to add PEM roots to platform trust.
- `BIOMCP_VARIANT_QUERY_GENE_ROUTING`: use explicit variant selectors.
- `DISGENET_API_KEY`: the DisGeNET gene section retires.
- `RUST_LOG`: the 0.9 tracing filter has no 1.0 logging configuration equivalent.

The source credential names `ONCOKB_TOKEN`, `NCBI_API_KEY`, `S2_API_KEY`, `NCI_API_KEY`, `OPENFDA_API_KEY`, `ORCID_ACCESS_TOKEN` and `ALPHAGENOME_API_KEY` remain recognized. Use `biomcp key set SOURCE` to keep values out of shell history. Stored keys override environment values. Use JSON `format`, `disable_sources`, `keys`, `ncbi_email`, `ca_bundle`, `proxy` and `http.allowed_hosts` for the corresponding settings. Proxy environment variables remain supported. Every source starts enabled; commercial users must disable the `noncommercial` and `licensed` groups and review publisher terms.

[Configuration](../docs/configuration.md) also takes these keys and defaults:

- `sync_timeout_seconds`: how long one `sync` may take, 600 seconds by default. Most syncs finish in seconds; `sync gtr` (252 MB) takes one to five minutes. A sync that runs out of time names the limit and this key.
- `drug_label_bytes`: how much label text one `--label-section` reply returns, from 6144 through 32768 bytes.
- `transcript_fit_seconds`: how long `variant normalize` waits for each check of which transcript a mismatched reference base fits.
- `mcp_queue_wait_seconds` and `mcp_queue_max_calls`: how long, and on stdio how many, MCP calls over the call limit wait for a turn, instead of being refused at once. `0` turns waiting off. Plain `serve --http` now queues too, and its `http_max_connections` defaults to twice its call limit. A call that waits too long gets `error.data.retry_after_seconds`.
- `mcp_reply_form` defaults to `both` in local and hosted servers, so older clients can read the JSON as text. Set it to `once` to send just the structured JSON.
- Source pacing defaults: openFDA allows 4 requests in flight at its unchanged rate, and keyless NCBI E-utilities calls pace at 5 requests per 2 seconds.

From 1.0.1, when NCBI, openFDA, NCI or Semantic Scholar rejects the API key you saved, the source's entry says so and says how to check or delete the key: `biomcp key check` and `biomcp key remove` on your machine, your account settings on a hosted server. For NCBI the entry's `reason` is now `rejected` in place of `bad-reply`.

From 1.0.2, when the rejected key came from an environment variable, the entry names the variable: ``NCBI rejected the API key in NCBI_API_KEY. Check it with `biomcp key check ncbi`, or correct or unset that variable.`` A key saved in the settings is used before the variable, and its message is unchanged.

## Output migration

Every JSON reply advertises its schema identity. Read `result` for records, `sources` for each source's outcome and use (`help sources` lists each source's publisher terms and link), `problems` for typed failures, `status` for completeness, `page` for paging and `next` for argument arrays. A `next` step may also carry `options`, the flags its call also takes, each with a placeholder to fill in; a refusal's first step is the corrected call when one exists. Commands have their own typed result shapes; 0.9 fields are not a compatibility interface. Missing optional values stay absent. Source-native identifiers and assertions remain separate when sources disagree. Counts preserve their source scope and never establish clinical eligibility or an assayed denominator.

The 0.9 metadata and error fields change as follows:

| 0.9 field | 1.0 migration |
| --- | --- |
| Flattened entity fields at the reply root | Read the command's `result` and its typed item or section shape. Gene cards, for example, use `result.items[].answer.gene`; article and trial cards have different schemas. |
| `_meta.evidence_urls[].label`, `_meta.evidence_urls[].url` | Read record URLs and source provenance from the result's schema. There is no universal evidence URL list. |
| `_meta.next_commands[]` | Read `next[].args` arrays with typed actions; do not split shell command strings. |
| `_meta.suggestions[]` | Read explicit next actions and source problems. No generated suggestion text is a compatibility field. |
| `_meta.section_sources[]` | Read `sources[]` and the source-native identities in each result. |
| `_meta.source_status[]`, `_meta.warnings[]`, `_meta.notes[]` | Read typed `sources[]`, `problems[]` and `status` for source failures, warnings and stale data. The old message strings are not compatibility fields. |
| `_meta.workflow`, `_meta.workflow_rationale`, `_meta.workflow_playbook` | Removed with automatic workflow selection. |
| `_meta.discovery_sources[]` | Removed with discover. Use explicit entity and source queries. |
| `_meta.not_found` | Read the typed problem and status for the requested command. |
| `_meta.alias_resolution.kind`, `requested_entity`, `query`, `canonical`, `canonical_id`, `confidence`, `match_tier`, `sources`, `candidates` | Read each command's explicit resolution and candidates. The old confidence tiers and cross-entity alias inference retire. |
| `error.code`, `error.message`, `error.source`, `error.recovery`, `error.limit_bytes`, `error.limit`, `error.unit` | Read `problems[]` and returned next actions. Error codes and limit fields use the advertised command schema. |
| Variant `filter_evaluation`, `requested_variant`, `resolution` at the reply root | Read the variant result's checked request, source outcomes and native candidates. Do not reuse old top-level projections. |
| Preview `values`, `returned`, `total`, `has_more`, `omitted_oversized` | Read the section or page schema and follow its continuation. A preview count never supplies a population denominator. |

The seven 0.9 public entity schemas also change their entire root contract: gene, variant, article, trial, drug, disease and pathway records now sit inside command-specific envelopes. Their [1.0 schemas](../crates/biomcp-types/schemas/) define every field. Source-specific sections no longer flatten into those seven shared records. Rebuild integrations against their command schema rather than treating a field of the same name as the same contract.

The following 0.9 entity fields leave the reply root. Every nested path beneath these roots also changes. Read each command's `result` schema for the new nesting and source-specific values. Derived clinical summaries and local analysis fields have no replacement unless their source record appears in that schema.

| Entity | 0.9 root fields replaced |
| --- | --- |
| gene | `symbol`, `name`, `entrez_id`, `ensembl_id`, `location`, `genomic_coordinates`, `omim_id`, `uniprot_id`, `summary`, `gene_type`, `aliases`, `clinical_diseases`, `clinical_drugs`, `clingen`, `gencc` |
| variant | `id`, `genome_build`, `genome_build_provenance`, `gene`, `hgvs_p`, `legacy_name`, `hgvs_c`, `rsid`, `cosmic_id`, `significance`, `significance_source`, `significance_evaluated`, `significance_note`, `clinvar_id`, `clinvar_review_status`, `clinvar_review_stars`, `conditions`, `consequence`, `cadd_score`, `polyphen_pred`, `sift_pred`, `conservation`, `expanded_predictions`, `population`, `cosmic_context`, `cgi_associations`, `civic`, `clinvar_conditions`, `clinvar_condition_reports`, `top_disease`, `cancer_frequencies`, `cancer_frequency_source`, `supporting_pmids`, `prediction` |
| article | `pmid`, `pmcid`, `doi`, `title`, `authors`, `journal`, `date`, `citation_count`, `publication_type`, `open_access`, `abstract_text`, `annotations`, `pubtator_fallback`, `source`, `score`, `is_retracted` |
| trial | `nct_id`, `source`, `title`, `status`, `phase`, `study_type`, `conditions`, `interventions`, `arms`, `arm_intervention_assignments`, `sponsor`, `enrollment`, `summary`, `start_date`, `completion_date`, `eligibility` |
| drug | `name`, `drugbank_id`, `chembl_id`, `unii`, `drug_type`, `mechanism`, `mechanisms`, `approval_date`, `approval_date_raw`, `approval_date_display`, `approval_summary`, `brand_names`, `route`, `targets`, `target`, `indications`, `pharm_classes`, `top_adverse_events` |
| disease | `id`, `name`, `definition`, `synonyms`, `parents`, `top_genes`, `associated_genes`, `treatment_landscape`, `recruiting_trial_count`, `top_variant`, `xrefs` |
| pathway | `id`, `name`, `species`, `summary`, `genes`, `events`, `enrichment` |

Cache failures now distinguish `fetch.cache_encoding`, `fetch.cache_filesystem`, `fetch.cache_internal` and `fetch.cache_limit`. Their `CacheProblem` wire values are `encoding`, `filesystem`, `internal` and `limit`. Genuine SQLite failures keep `fetch.cache_database`; unreadable stored snapshots keep `fetch.cache_snapshot`. The former use of the database code for these other failures has no compatibility alias. Handle each typed code instead of treating every local failure as a database failure.

Identifier schemas now enforce the same bounds as their checked values. These exact restrictions also apply wherever a command embeds the identifier, including `VariantInput`.

| Identifier | Accepted numeric range |
| --- | --- |
| VCV version | 1 through 4,294,967,295 |
| RCV version | 1 through 4,294,967,295 |
| SCV version | 1 through 4,294,967,295 |
| COSMIC number | 1 through 18,446,744,073,709,551,615 |
| ClinVar variation number | 1 through 4,294,967,295 |
| ClinVar allele number | 1 through 4,294,967,295 |
| ClinVar branch of `VariantId` | 1 through 4,294,967,295 |
| OMIM number | Six digits with a first digit from 1 through 6 |

`VariantInput` applies the ClinVar variation bound to both bare numbers and `clinvar:` IDs. Other identifier namespaces keep their own bounds. Author IDs require `semantic-scholar:ID` or a checked `orcid:ID`; `semanticscholar:ID` is removed from `AuthorId`, embedded author records and selector schemas. Author errors now describe only the canonical ID spellings and pattern. Their error code stays the same. The `--source semanticscholar` source selector remains accepted.

ClinVar VCV, RCV and SCV equality and hashing include the version. Rust callers can use `same_accession` to compare accessions across versions. Variable-width accession output uses its canonical spelling, so `LRG_0001t01` becomes `LRG_1t1`. Fixed-width accessions such as `NM_000546` retain their zero padding.

The schema identity changes below compare this release's schemas with the preserved `release/migration-schema-baseline.tar.gz` history. The [schema directory](../crates/biomcp-types/schemas/) defines output fields and required values. In particular, adverse-event snapshot fields become optional when a cache write fails; callers must handle their absence. A major bump permits an intentional breaking schema change. The schema check does not prohibit all breaking changes.

Trial search pages, cards, headers and document replies use new schema versions to allow null for rejected source fields. Existing valid values keep their representation.

Use `--record-type` and `--find` on `get trial ID results` to filter posted records before paging. In typed MCP these fields are `record_type` and `find`. Large article abstracts now carry an excerpt notice, repeated gnomAD group warnings share a count, and replies offer at most five disambiguation steps. See [Reading shorter replies](../docs/configuration.md#reading-shorter-replies).

Posted trial results are an explicit exception to the 1.0 command freeze. `get trial ID results` adds the ClinicalTrials.gov results section, including native group values, units, parameter and dispersion labels, analyses and adverse-event tables. The trial-cards reply schema adds `card.results_first_posted` and `sections.results`; the trial-get schema adds the `results` section. The card date is the first public posting date, not submission or last update. Values are reported source values, with no clinical calculations.

Replies also change in these ways:

- `sources[]` entries no longer carry `terms` and `terms_url`; `help sources` lists each source's terms and link. Reply schemas took a new major version for this.
- `--fields a,b` on an entity search, or a `fields` list beside `action` on a typed entity tool, keeps only those top-level fields of each row, plus the row's required and identifier fields and the whole envelope. `help search ENTITY` lists the names on a `Fields:` line, and the research `search` and `fetch` tools refuse it. Trial rows' `conditions`, `interventions` and `url` became optional so trials can narrow.
- Supported get routes can return several sections in one reply. For example, `biomcp get gene KRAS clingen pathways` requests two named sections. For drug sections, use sections that share a source. A multi-section drug reply, `biomcp.drug-sections/1`, states the drug identity once. A label read can request several headings with `--label-section`. Check the command help for supported combinations.
- Every search and section page reports the source's total or says the source gives none, and a page cut short by a limit says so and offers the next page. Totals from several sources are never added together. JSON replies write the envelope's `page`, and each page's total and offset, before the rows.
- A section that is empty for a record the source holds is `complete` with an empty list; `absent` means the source does not hold the record.
- An empty section names in `record` the identifier its source was asked, such as Reactome asked for `UniProt` `P33981`, and Markdown says `reactome returned no data for UniProt:P33981.`, so an empty answer reads as the source's own answer rather than a failed lookup. Gene, protein, article citation and indexing, and cell-line ChEMBL sections fill it.
- An FDA PMA or 510(k) `--name` search that finds nothing says `--name` matched only the trade or device name, and offers the same words as `--manufacturer`, the FDA applicant, as its next step: `--name Tempus` finds no PMA, while `--manufacturer Tempus` finds P210011, xT CDx.
- From 1.0.2, a `search gwas --trait` that finds no associations names every GWAS Catalog trait whose label holds your words, shortest name first, in place of three. `--trait diabetes` names all 18, type 2 diabetes mellitus (MONDO_0005148) among them. When more than 25 match, it names 25 and gives the total. When more than 50 match, those 25 are the shortest of the first 50 the catalog sends, so other matches can be shorter: `--trait carcinoma` (148 matches) doesn't name breast carcinoma. `next` still offers the first three. With 11 to 50 matches the reply is now `absent`, with exit code 1, as it already was with up to 10; it was `partial`, with exit code 0.
- An empty, partial or failed reply says why, and a failed reply names its cause in `problems`. A source reply over the size limit fails as `too-large`, not `bad-reply`. An unknown pool or snapshot name is `usage.arguments`, no longer `pool.expired`. Offline, an expired cached not-found says current absence is unknown.
- MCP replies list each object's fields in the same order as CLI JSON.
- Markdown shows source text's full stops, colons and @ signs as plain characters, and a source value cannot become a list, code block or link. Source line breaks print as spaces, never as a literal `\u{000a}`; Markdown text fields keep real line breaks.
- From 1.0.1, Markdown also shows source text's `&`, `<` and `>` as plain characters, with a backslash where one would act as Markdown or HTML, and a source value still cannot become a heading, list, table, code block, link or HTML. Source text with several lines now prints on several lines; only in a table cell do its line breaks become spaces. Simple `sup`, `sub`, `i` and `b` tags are dropped, with `^` or `_` where the meaning needs it, so `10<sup>6</sup>` reads `10^6`. JSON keeps the source's own text.
- From 1.0.1, Markdown shows abstracts as plain words. In abstracts, article text and captions, the article reader's bold and italic stars are gone, so `*TP53*` reads `TP53`. Article text still shows heading, list and table marks with backslashes, as in `\#\# Results`, and citation numbers as `\[\[4]]`. Square brackets in any source text are plain, as in `[95% CI]`, with a backslash only where one could form a link, footnote or task box. JSON keeps the reader's marks.
- From 1.0.1, a Markdown reply opens with its answer. An error or an incomplete status comes first, then the result, problems, sources, page, next steps and query. Columns with the same name take their parent's name, lists are joined with commas, and dates read `2028-08-01 (estimated)`. Search tables start with the record's ID and title, show at most eight columns and name the fields they leave out. Variant searches print one row for each variant. JSON and MCP replies don't change.
- From 1.0.2, a Markdown search table shows what the search matched. A LitSense search shows the sentence it found for each paper, in the column `Sentence`. A variant row with a matching transcript shows only the matching transcripts' changes, and the line under the table says that other transcripts' changes were left out. Search replies join the values of one cell with semicolons, so `Carcinoma, Non-Small-Cell Lung` reads as one condition. JSON and MCP replies don't change.
- `version --verbose` no longer lists schema versions; `biomcp schema` does.
- A refusal's first `next` step is the corrected call when one exists. Common mistyped forms, such as `-q`, `-c` or `-i`, `--section` where the section is a word after the ID, or a retired option, fail with an error naming the option and the working call. A typed call refused for an unknown argument gets the same fixes as the CLI. When several sources could fix a missing input, the refusal offers help instead of guessing a source.
- A usage refusal's `error.message` says whether `error.option` was missing, given without a value, unknown, repeated, not accepted with the other options given, or given a value it does not accept, in place of one missing-or-invalid sentence. `valid_values` describes a free-text option by its own meaning, a comma-separated option given twice is offered once with its values joined, and a `--fields` name inside a row field, such as an article's `title` in `header`, is offered as that field.
- `get variant ID oncokb` no longer refuses the `oncokb` section word when `--build` or `--tumor-type` is missing. Without an OncoKB key the section is skipped as `no-key` with `help key oncokb` as the next step; with a key, missing context skips it with `help get variant` as the next step, as `all` already did.
- Help answers the underscore entity names that `help questions` prints, such as `help adverse_event`. `help get drug approvals` shows one section's help with only the options that section accepts. Generated command help uses the same plain words as the option details below it, "source" and "exact" rather than "native" and "literal". An option limited to some sources says `Only with --source X`, and each command-wide line appears once.

## Typed tool names for 0.x and hosted users

The typed tools of earlier builds, including the hosted server's tools, are gone. The reference tool is removed, the help tool is now `help`, and every other typed tool name is replaced by an entity tool and an action. Move a call's arguments into the object named after the action. A reference call that named the protein-get command with its arguments now calls `protein` with `{"action":"get","get":{"id":"P04637"}}`. A `biomcp`, `search` or `fetch` call takes the same arguments. Agents that cache tool names must refresh their tool list. This table maps each old name to its new tool and action. Where one old command appears twice, both tools carry it.

<!-- retired-tools:start -->
| Old tool or reference command | New tool | Action |
| --- | --- | --- |
| `biomcp_reference` | the entity tool for the thing | the action in the rows below |
| `biomcp_help` | `help` | none |
| `search_gene` | `gene` | `search` |
| `get_gene` | `gene` | `get` |
| `search_pgx` | `gene` | `pgx` |
| `get_pgx` | `gene` | `pgx_get` |
| `search_gwas` | `gene` | `gwas` |
| `search_variant` | `variant` | `search` |
| `get_variant` | `variant` | `get` |
| `variant_normalize` | `variant` | `normalize` |
| `variant_assertions` | `variant` | `assertions` |
| `variant_population` | `variant` | `population` |
| `variant_recurrence` | `variant` | `recurrence` |
| `search_gwas` | `variant` | `gwas` |
| `get_gwas` | `variant` | `gwas_get` |
| `search_disease` | `disease` | `search` |
| `get_disease` | `disease` | `get` |
| `search_gwas` | `disease` | `gwas` |
| `search_drug` | `drug` | `search` |
| `get_drug` | `drug` | `get` |
| `get_pgx` | `drug` | `pgx_get` |
| `search_trial` | `trial` | `search` |
| `get_trial` | `trial` | `get` |
| `trial_document` | `trial` | `document` |
| `search_organization` | `trial` | `organization_search` |
| `search_biomarker` | `trial` | `biomarker_search` |
| `get_biomarker` | `trial` | `biomarker_get` |
| `search_article` | `article` | `search` |
| `get_article` | `article` | `get` |
| `article_text` | `article` | `text` |
| `article_pdf` | `article` | `pdf` |
| `article_supplement` | `article` | `supplement` |
| `article_citations` | `article` | `citations` |
| `article_references` | `article` | `references` |
| `article_citation_evidence` | `article` | `citation_evidence` |
| `article_recommendations` | `article` | `recommendations` |
| `search_author` | `article` | `author_search` |
| `get_author` | `article` | `author_get` |
| `author_papers` | `article` | `author_papers` |
| `search_protein` | `protein` | `search` |
| `get_protein` | `protein` | `get` |
| `protein_features` | `protein` | `features` |
| `protein_isoforms` | `protein` | `isoforms` |
| `protein_domains` | `protein` | `domains` |
| `protein_complexes` | `protein` | `complexes` |
| `protein_complex_members` | `protein` | `complex_members` |
| `protein_structures` | `protein` | `structures` |
| `protein_sequence` | `protein` | `sequence` |
| `search_pathway` | `pathway` | `search` |
| `get_pathway` | `pathway` | `get` |
| `pathway_genes` | `pathway` | `genes` |
| `pathway_events` | `pathway` | `events` |
| `search_phenotype` | `phenotype` | `search` |
| `get_phenotype` | `phenotype` | `get` |
| `search_adverse_event` | `adverse_event` | `search` |
| `get_adverse_event` | `adverse_event` | `get` |
| `search_diagnostic` | `diagnostic` | `search` |
| `get_diagnostic` | `diagnostic` | `get` |
| `search_cell_line` | `cell_line` | `search` |
| `get_cell_line` | `cell_line` | `get` |
| `cell_line_assay_count` | `cell_line` | `assays` |
| `search_study` | `study` | `search` |
| `get_study` | `study` | `get` |
| `search_gwas` | `study` | `gwas` |
| `get_gwas` | `study` | `gwas_get` |
<!-- retired-tools:end -->
