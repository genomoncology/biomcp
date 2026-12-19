# Command reference

Generated from the command grammar and schema help. Run `make docs-generate` to update.

The blocks below show the command grammar in text form. The CLI's `--help` returns structured JSON by default.

Options shown on the root command apply to its subcommands. Query sections and source rules follow each command.

Listed choices accept any letter case; replies use their listed spelling.

## biomcp

```text
Retrieve source records for biomedical evidence questions.

Usage: biomcp [OPTIONS] <COMMAND>

Commands:
  search      Search source records by entity and checked filters.
  get         Retrieve one entity and its source sections.
  author      Read papers attributed to a source author record.
  cell-line   Read source cell line assay counts.
  protein     Read protein sequences, features and source relationships.
  pathway     Read pathway genes and source events.
  article     Read article text, references, citations and files.
  trial       Read trial groups and public documents.
  variant     Read source variant assertions, populations and recurrence.
  sync        Synchronize a local source bundle.
  skill       Read embedded guidance and worked examples. No source requests. Overview and catalog are bounded by the embedded payload; install and status return one summary. Install writes only inside DIR and refuses symbolic links and parent traversal.
  source      List source names as JSON. No source requests or key reads.
  version     Print version; --verbose adds build and path provenance. No source requests or key reads.
  mcp-config  Print MCP configuration with this executable’s absolute path. JSON formats name their top-level object and retain released client aliases. The codex client prints its shell registration command. No source requests or key reads.
  health      Report source terms and bounded reachability.
  store       Manage local cached replies and snapshots.
  key         Register and manage source credentials without showing values.
  serve       Serve MCP over standard input or HTTP.
  schema      List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.
  saved       Keep searches, lists of records and notes in saved.sqlite in the data folder; a cache clean or upgrade keeps them.
  help        Describe commands and their arguments.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

-h, --help: Print scoped command help without source requests.
-V, --version: Print the installed version without source requests.
Entity-first order also runs on the command line: gene get BRAF runs get gene BRAF.

```

search: Search source records by entity and checked filters.
get: Retrieve one entity and its source sections.
author: Read papers attributed to a source author record.
cell-line: Read source cell line assay counts.
protein: Read protein sequences, features and source relationships.
pathway: Read pathway genes and source events.
article: Read article text, references, citations and files.
trial: Read trial groups and public documents.
variant: Read source variant assertions, populations and recurrence.
sync: Synchronize a local source bundle.
skill: Read embedded guidance and worked examples
source: List source names as JSON
version: Print version; --verbose adds build and path provenance
mcp-config: Print MCP configuration with this executable’s absolute path
health: Report source terms and bounded reachability.
store: Manage local cached replies and snapshots.
key: Register and manage source credentials without showing values.
serve: Serve MCP over standard input or HTTP.
schema: List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.
saved: Keep searches, lists of records and notes in saved.sqlite in the data folder; a cache clean or upgrade keeps them.
help: Describe commands and their arguments.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

- `--format`: Choose JSON or Markdown output; configuration can change the default. Value form: string; example: --format json.
- `--disable-sources`: Exclude source names or source terms groups. Value form: string; example: --disable-sources civic.
- `--source-pacing`: Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Value form: string; example: --source-pacing '{}'.
- `--config`: Read configuration from this file. Value form: string; example: --config config.json.
- `--offline`: Read local data without source requests. Value form: boolean; example: --offline.
- `--fresh`: Request fresh source data instead of cached replies. Value form: boolean; example: --fresh.
- `--help`: Print scoped command help without source requests. Value form: boolean; example: --help.
- `--version`: Print the installed version without source requests. Value form: boolean; example: --version.

## biomcp search

```text
Search source records by entity and checked filters.

Usage: biomcp search [OPTIONS] <COMMAND>

Commands:
  biomarker      Find NCI biomarker concepts by name or synonym. The public tier returns codes, name, type, trial count, synonyms, parent_ids, ancestor_ids and eligibility_criterion. These concepts differ from diagnostic --biomarker filters and exact trial --variant text. Use search trial --source nci --biomarker-code CODE for trials that list an exact concept. Source criteria do not establish patient eligibility.
  author         Exact author name query and source window; positional text maps to query.
  organization   Find NCI organizations. Names are not unique; trial counts cover every status, including closed trials. No organization ID or get is available.
  cell-line      One source cell line search with optional text, species, disease, variation and derived-line filters.
  gwas           Source associations in default p-value-ascending order. Reports no personal risk, causal variant or gene, or clinical interpretation of a statistic.
  protein        Search five reviewed human UniProt headers by exact text or exact gene.
                 No variant effect, structure, interaction or clinical meaning is inferred. No bioinformatics tool runs.
  phenotype      Search exact human HP term candidates through Monarch with bounded source pages, or give only HP IDs, comma-separated, to get Monarch's one ranked list of genes or diseases most similar to that set. A term lookup answers terminology and a ranking orders source candidates; neither establishes a diagnosis.
  pathway        Search Reactome (default) or WikiPathways human pathways. Membership names a source and release; it implies no therapy, response or actionability. No enrichment is calculated.
  study          Exact stored metadata search; text is never parsed as a query language. No frequency, denominator, survival or comparison is calculated. Source counts keep their source names.
  pgx            CPIC pairs by gene or drug, or ClinPGx clinical annotations by variant or drug.
                 Give one selector and its source. By default, returns five rows per page.
  diagnostic     Search five source records by default. FDA device recalls cover every medical device and show class; totals count recall records, without harm inference.
  adverse-event  Search five report headers by default. MAUDE accepts device text or a manufacturer, product-code, problem or event-type filter. One report may list several devices; filters may match different devices. VAERS accepts MMR, COVID19, COVID-19 vaccine or one exact qualified source influenza code, matched without case; use influenza to list codes and labels. Tables remain separate and are never summed. One report may list several vaccines. VAERS returns five reported symptom rows by default; seriousness and age select independent tables. Counts are reports, not people. Reports do not show that a vaccine caused an event and cannot measure risk or compare vaccine safety.
  disease        Search by text, SEER site name, or HPO annotations.
  drug           Search one drug source. FDA drug recalls accept a name or source firm, classification, status, reason and initiation dates; counts are recall records. WHO prequalification accepts a name, area or date range. openFDA labels also accept exact indication or mechanism wording. Drugs@FDA accepts a name, applicant or approval dates. FDA signals take a drug or report text. FDA withdrawals take a drug, indication or withdrawal date (YYYY, YYYY-MM or YYYY-MM-DD). Purple Book takes a proprietary name, proper name or BLA and lists FDA licenses.
  gene           Search genes by text, cytoband, or their intersection, with ClinGen dosage regions that match.
  article        Checked search selectors and pool cursor.
  trial          Search ClinicalTrials.gov or keyed NCI with source counts. NCI --facility matches exact organization names; a listed site is not necessarily enrolling.
  variant        Discover source candidates by checked selectors or a gene and protein phrase such as BRAF V600E.
  grant          Search research projects in NIH RePORTER by topic, investigator, organization and fiscal year. Each row is one award for one fiscal year: a project funded for five years gives five rows, and a multi-part award gives a parent row plus one row per component (`subproject`). An investigator name matches any investigator with each word anywhere in their name; check `investigators[].profile_id` and search again with investigator_id (--investigator-id on the command line).

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search source records by entity and checked filters.


## biomcp search biomarker

```text
Find NCI biomarker concepts by name or synonym. The public tier returns codes, name, type, trial count, synonyms, parent_ids, ancestor_ids and eligibility_criterion. These concepts differ from diagnostic --biomarker filters and exact trial --variant text. Use search trial --source nci --biomarker-code CODE for trials that list an exact concept. Source criteria do not establish patient eligibility.

Usage: biomcp search biomarker [OPTIONS] --source <source>

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Maximum headers per local page.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --name <name>
          Source partial name or synonym search.

      --offset <offset>
          Offset within the complete retained observation.

      --pool <pool>
          Snapshot identity retained by continuation commands.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --source <source>
          Explicit keyed NCI source.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search NCI biomarker concepts by name or synonym. Sources: nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--limit`: Maximum headers per local page. Value form: integer; example: --limit 5.
- `--name`: Source partial name or synonym search. Value form: string; example: --name PD-L1.
- `--offset`: Offset within the complete retained observation. Value form: integer; example: --offset 0.
- `--pool`: Snapshot identity retained by continuation commands. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--source`: Explicit keyed NCI source. Value form: string; example: --source nci.

## biomcp search author

```text
Exact author name query and source window; positional text maps to query.

Usage: biomcp search author [OPTIONS] <query>

Arguments:
  <query>
          Exact query from the positional argument.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

  -l, --limit <limit>
          Bounded source page size.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source offset.

      --pool <pool>
          Retained page identity.

      --source <source>
          Source; auto uses PubMed if Semantic Scholar is off.
          PubMed accepts names or topics and returns unresolved names on papers.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search research paper authors. Sources: pubmed, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--limit`: Bounded source page size. Value form: integer; example: --limit 5.
- `--offset`: Source offset. Value form: integer; example: --offset 0.
- `--pool`: Retained page identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `query`: Exact query from the positional argument.
Form: search author QUERY; not --query.
- `--source`: Source; auto uses PubMed if Semantic Scholar is off.
PubMed accepts names or topics and returns unresolved names on papers. Value form: string; example: --source semanticscholar.

## biomcp search organization

```text
Find NCI organizations. Names are not unique; trial counts cover every status, including closed trials. No organization ID or get is available.

Usage: biomcp search organization [OPTIONS] --source <source>

Options:
      --city <city>
          Source organization city.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --country <country>
          Source organization country.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --distance <distance>
          Positive radius with explicit mi or km units.

      --family <family>
          Source organization family.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --lat <lat>
          Radius center latitude in degrees; requires lon and distance.

      --limit <limit>
          Five headers by default, at most fifty.

      --lon <lon>
          Radius center longitude in degrees; requires lat and distance.

      --name <name>
          NCI partial organization name; names are not unique.

      --offset <offset>
          Offset within the complete retained organization snapshot.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --pool <pool>
          Snapshot identity retained by continuation commands.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --postal-code <postal_code>
          Source postal code.

      --source <source>
          Explicit keyed NCI source.

      --state <state>
          Source state or province.

```

Search clinical research organizations. Sources: nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--city`: Source organization city. Value form: string; example: --city Boston.
- `--country`: Source organization country. Value form: string; example: --country 'United States'.
- `--distance`: Positive radius with explicit mi or km units. Value form: string; example: --distance '10 mi'.
- `--family`: Source organization family. Value form: string; example: --family 'Dana-Farber/Harvard Cancer Center'.
- `--lat`: Radius center latitude in degrees; requires lon and distance. Value form: string; example: --lat 42.3469.
- `--limit`: Five headers by default, at most fifty. Value form: integer; example: --limit 5.
- `--lon`: Radius center longitude in degrees; requires lat and distance. Value form: string; example: --lon -71.1025.
- `--name`: NCI partial organization name; names are not unique. Value form: string; example: --name Dana-Farber.
- `--offset`: Offset within the complete retained organization snapshot. Value form: integer; example: --offset 0.
- `--pool`: Snapshot identity retained by continuation commands. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--postal-code`: Source postal code. Value form: string; example: --postal-code 02215.
- `--source`: Explicit keyed NCI source. Value form: string; example: --source nci.
- `--state`: Source state or province. Value form: string; example: --state MA.

## biomcp search cell-line

```text
One source cell line search with optional text, species, disease, variation and derived-line filters.

Usage: biomcp search cell-line [OPTIONS] [query]

Arguments:
  [query]
          Exact source query from the positional argument.

Options:
      --disease <disease>
          Cellosaurus disease: NCIt name or ID, such as Melanoma or C3224 (melanoma); a name matches as a phrase, without narrower NCIt diseases.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --exclude-derived[=<exclude_derived>]
          Leave out lines derived from a parent line; needs another search term.

          [default: false]
          [possible values: true, false]

      --gene <gene>
          Gene symbol, alias or previous symbol (for example KRAS); looked up in HGNC first and matched under the approved symbol.

  -l, --limit <limit>
          Source page size.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --mutation <mutation>
          Cellosaurus variation text, as the source writes it (for example p.Gly12Asp).

      --offset <offset>
          Source start offset.

      --protein <protein>
          Protein change, sent in the source's spelling (G12D is sent as p.Gly12Asp).

      --species <species>
          Cellosaurus species: NCBI Taxonomy name or ID (for example Homo sapiens or 9606).

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search cell lines by name or identifier. Sources: cellosaurus.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--disease`: Cellosaurus disease: NCIt name or ID, such as Melanoma or C3224 (melanoma); a name matches as a phrase, without narrower NCIt diseases. Value form: string; example: --disease Melanoma.
- `--exclude-derived`: Leave out lines derived from a parent line; needs another search term. Value form: boolean; example: --exclude-derived.
- `--gene`: Gene symbol, alias or previous symbol (for example KRAS); looked up in HGNC first and matched under the approved symbol. Value form: string; example: --gene KRAS.
- `--limit`: Source page size. Value form: integer; example: --limit 25.
- `--mutation`: Cellosaurus variation text, as the source writes it (for example p.Gly12Asp). Value form: string; example: --mutation p.Gly12Asp.
- `--offset`: Source start offset. Value form: integer; example: --offset 0.
- `--protein`: Protein change, sent in the source's spelling (G12D is sent as p.Gly12Asp). Value form: string; example: --protein G12D.
- `query`: Exact source query from the positional argument.
Form: search cell-line QUERY; not --query.
- `--species`: Cellosaurus species: NCBI Taxonomy name or ID (for example Homo sapiens or 9606). Value form: string; example: --species 'Homo sapiens'.

## biomcp search gwas

```text
Source associations in default p-value-ascending order. Reports no personal risk, causal variant or gene, or clinical interpretation of a statistic.

Usage: biomcp search gwas [OPTIONS] [query]

Arguments:
  [query]
          Exact source mapped gene; legacy positional query aliases this field.

Options:
      --extended-geneset[=<extended_geneset>]
          Source extended gene set; requires gene.

          [default: false]
          [possible values: true, false]

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

  -g, --gene <gene>
          Exact source mapped gene; legacy positional query aliases this field.

      --include-child-traits[=<include_child_traits>]
          Source child-trait expansion; requires trait_id.

          [default: false]
          [possible values: true, false]

  -l, --limit <limit>
          Maximum association rows.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offset <offset>
          Source association offset.

      --p-value <p_value>
          Inclusive positive probability in scientific notation. Requires the default p-value-ascending order; no sort option is available. The qualifying total stays unknown until the ordered walk reaches its end.

      --pool <pool>
          Retained threshold walk identity; requires a threshold.

      --pubmed <pubmed>
          Exact source publication identity.

      --studies[=<studies>]
          Return the publication's studies.

          [default: false]
          [possible values: true, false]

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --study <study>
          Exact source study accession.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --trait <trait>
          Exact source efo_trait label; never searches reported_trait prose.

      --trait-id <trait_id>
          Exact source ontology identity.

      --variant <variant>
          Exact source rsID.

```

Search genetic associations in GWAS Catalog. Sources: gwas.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--extended-geneset`: Source extended gene set; requires gene. Value form: boolean; example: --extended-geneset.
- `--gene`: Exact source mapped gene; legacy positional query aliases this field. Value form: string; example: --gene FGFR2.
- `--include-child-traits`: Source child-trait expansion; requires trait_id. Value form: boolean; example: --include-child-traits.
- `--limit`: Maximum association rows. Value form: integer; example: --limit 3.
- `--offset`: Source association offset. Value form: integer; example: --offset 3.
- `--p-value`: Inclusive positive probability in scientific notation. Requires the default p-value-ascending order; no sort option is available. The qualifying total stays unknown until the ordered walk reaches its end. Value form: string; example: --p-value 4e-254.
- `--pool`: Retained threshold walk identity; requires a threshold. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--pubmed`: Exact source publication identity. Value form: string; example: --pubmed 17529967.
- `query`: Exact source mapped gene; legacy positional query aliases this field.
Form: search gwas QUERY; not --query.
- `--studies`: Return the publication's studies. Value form: boolean; example: --studies.
- `--study`: Exact source study accession. Value form: string; example: --study GCST000035.
- `--trait`: Exact source efo_trait label; never searches reported_trait prose. Value form: string; example: --trait 'Alzheimer disease'.
- `--trait-id`: Exact source ontology identity. Value form: string; example: --trait-id MONDO_0004989.
- `--variant`: Exact source rsID. Value form: string; example: --variant rs2981582.

## biomcp search protein

```text
Search five reviewed human UniProt headers by exact text or exact gene.
No variant effect, structure, interaction or clinical meaning is inferred. No bioinformatics tool runs.

Usage: biomcp search protein [OPTIONS] [query]

Arguments:
  [query]
          Exact text, exclusive with gene.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --gene <gene>
          Gene symbol, alias or previous symbol; looked up in HGNC first and searched under the approved symbol.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Five rows by default; no more than 25.

      --offset <offset>
          Source/retained result offset.

      --pool <pool>
          Exact retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --reviewed[=<reviewed>]
          Reviewed human scope stays enabled; unreviewed search is deferred.

          [default: false]
          [possible values: true, false]

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search reviewed human proteins in UniProt. Sources: uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--gene`: Gene symbol, alias or previous symbol; looked up in HGNC first and searched under the approved symbol. Value form: string; example: --gene BRAF.
- `--limit`: Five rows by default; no more than 25. Value form: integer; example: --limit 25.
- `--offset`: Source/retained result offset. Value form: integer; example: --offset 0.
- `--pool`: Exact retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `query`: Exact text, exclusive with gene.
Form: search protein QUERY; not --query.
- `--reviewed`: Reviewed human scope stays enabled; unreviewed search is deferred. Value form: boolean; example: --reviewed.

## biomcp search phenotype

```text
Search exact human HP term candidates through Monarch with bounded source pages, or give only HP IDs, comma-separated, to get Monarch's one ranked list of genes or diseases most similar to that set. A term lookup answers terminology and a ranking orders source candidates; neither establishes a diagnosis.

Usage: biomcp search phenotype [OPTIONS] <text>

Arguments:
  <text>
          Unchanged exact term search text, or HP IDs separated by commas to rank genes or diseases for the set.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --group <group>
          HP IDs only: rank genes, the default, or diseases.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

  -l, --limit <limit>
          Maximum source headers, default five.

      --metric <metric>
          HP IDs only: the Monarch similarity metric to rank by.

      --offset <offset>
          Source row offset; a ranked HP ID set has no further pages.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --search-mode <search_mode>
          HP IDs only: hybrid (default) or slower full.

      --source <source>
          Monarch only; HPO search is unsupported.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search human phenotypes in HPO. Sources: monarch.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--group`: HP IDs only: rank genes, the default, or diseases. Value form: string; example: --group diseases.
- `--limit`: Maximum source headers, default five. Value form: integer; example: --limit 3.
- `--metric`: HP IDs only: the Monarch similarity metric to rank by. Value form: string; example: --metric phenodigm-score.
- `--offset`: Source row offset; a ranked HP ID set has no further pages. Value form: integer; example: --offset 0.
- `--search-mode`: HP IDs only: hybrid (default) or slower full. Value form: string; example: --search-mode full.
- `--source`: Monarch only; HPO search is unsupported. Value form: string; example: --source monarch.
- `text`: Unchanged exact term search text, or HP IDs separated by commas to rank genes or diseases for the set.
Form: search phenotype TEXT; not --text.

## biomcp search pathway

```text
Search Reactome (default) or WikiPathways human pathways. Membership names a source and release; it implies no therapy, response or actionability. No enrichment is calculated.

Usage: biomcp search pathway [OPTIONS] [query]

Arguments:
  [query]
          Exact source query; exclusive with gene and top-level discovery.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --fresh[=<fresh>]
          Request a new retained observation.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --gene <gene>
          A human gene symbol, gene identifier or UniProt accession. Reactome only.

  -l, --limit <limit>
          Five rows by default, one to fifty. Reactome rows equals this limit without refill.

      --offset <offset>
          Source Reactome Start row or retained WikiPathways catalog offset.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --pool <pool>
          Retained snapshot identity for deterministic continuation.

      --source <source>
          Sources in caller order; repeated sources take turns without title joins.

      --top-level[=<top_level>]
          Source human Reactome top-level discovery, exclusive with text and gene.

          [default: false]
          [possible values: true, false]

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

```

Search human biological pathways. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--fresh`: Request a new retained observation. Value form: boolean; example: --fresh.
- `--gene`: A human gene symbol, gene identifier or UniProt accession. Reactome only. Value form: string; example: --gene MIR21.
- `--limit`: Five rows by default, one to fifty. Reactome rows equals this limit without refill. Value form: integer; example: --limit 5.
- `--offset`: Source Reactome Start row or retained WikiPathways catalog offset. Value form: integer; example: --offset 0.
- `--pool`: Retained snapshot identity for deterministic continuation. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `query`: Exact source query; exclusive with gene and top-level discovery.
Form: search pathway QUERY; not --query.
- `--source`: Sources in caller order; repeated sources take turns without title joins. Value form: repeatable values (repeat the flag); example: --source reactome.
- `--top-level`: Source human Reactome top-level discovery, exclusive with text and gene. Value form: boolean; example: --top-level.

## biomcp search study

```text
Exact stored metadata search; text is never parsed as a query language. No frequency, denominator, survival or comparison is calculated. Source counts keep their source names.

Usage: biomcp search study [OPTIONS] [text]

Arguments:
  [text]
          Exact study ID, name or description text, without synonyms or typo repair.

Options:
      --cancer-type <cancer_type>
          Exact cBioPortal cancer-type code; no OncoTree conversion.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Maximum headers per page.

      --offset <offset>
          Zero-based offset in the checked snapshot.

      --pool <pool>
          Opaque continuation retaining the catalog revision and selectors.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search cancer genomics studies in cBioPortal. Sources: cbioportal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--cancer-type`: Exact cBioPortal cancer-type code; no OncoTree conversion. Value form: string; example: --cancer-type mixed.
- `--limit`: Maximum headers per page. Value form: integer; example: --limit 1.
- `--offset`: Zero-based offset in the checked snapshot. Value form: integer; example: --offset 0.
- `--pool`: Opaque continuation retaining the catalog revision and selectors. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `text`: Exact study ID, name or description text, without synonyms or typo repair.
Form: search study TEXT; not --text.

## biomcp search pgx

```text
CPIC pairs by gene or drug, or ClinPGx clinical annotations by variant or drug.
Give one selector and its source. By default, returns five rows per page.

Usage: biomcp search pgx [OPTIONS] --source <source>

Options:
      --cpic-level <cpic_level>
          Exact CPIC level, including B/C.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --drug <drug>
          Drug name for CPIC or ClinPGx.

      --gene <gene>
          Gene symbol for CPIC pairs.

      --limit <limit>
          Rows per source page.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offset <offset>
          Source offset.

      --source <source>
          Source of pairs or clinical annotations.

      --variant <variant>
          dbSNP rsID for ClinPGx.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search CPIC pairs or ClinPGx clinical annotations. Sources: clinpgx, cpic.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset.

- `--cpic-level`: Exact CPIC level, including B/C. Value form: string; example: B/C; only with --source cpic.
- `--drug`: Drug name for CPIC or ClinPGx. Value form: string; example: warfarin.
- `--gene`: Gene symbol for CPIC pairs. Value form: string; example: DPYD; only with --source cpic.
- `--limit`: Rows per source page. Value form: integer; example: 1.
- `--offset`: Source offset. Value form: integer; example: 0.
- `--source`: Source of pairs or clinical annotations. Value form: string; example: cpic.
- `--variant`: dbSNP rsID for ClinPGx. Value form: string; example: rs12777823; only with --source clinpgx.

## biomcp search diagnostic

```text
Search five source records by default. FDA device recalls cover every medical device and show class; totals count recall records, without harm inference.

Usage: biomcp search diagnostic [OPTIONS] --source <source>

Options:
      --aggregate <aggregate>
          Count by product code.
          Also counts every matching record by FDA product code, up to openFDA's 1,000 codes, and says whether the counts sum to the total; fda-510k only, first page.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --biomarker <biomarker>
          Biomarker name in a cell.
          Whole name in the individual table's biomarker cell, any case, surrounding spaces ignored: PIK3CA matches "PIK3CA, AKT1, and PTEN", not PIK3CA2. A cell naming it only as "Not NAME", such as "Not MSI-High", is returned with biomarker_negated: true, kept whatever --fields names. The group table is not searched; problems name it as filter.unsupported.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --bundle-revision <bundle_revision>
          Stored bundle revision.
          Immutable stored bundle revision retained by a continuation.

      --classification <classification>
          FDA recall class.
          Source enforcement classification; FDA device recalls only. Selects enforcement records, which carry no product code.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --classification-name <classification_name>
          FDA classification name phrase.
          Phrase in openFDA's 510(k) openfda.device_name, FDA's name for the product code's device type, not the submitted device_name --name matches; 510(k) only.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --condition <condition>
          Condition name text (gtr only).
          Text in GTR condition_identifiers, the test's condition names, matched like the GTR --name.

      --condition-id <condition_id>
          Exact MedGen:CUI.
          Exact MedGen:CUI identifier only; with a gene, tests that list both.

      --date-from <date_from>
          First row date, YYYY-MM-DD.
          Inclusive newest date in an FDA companion row's device cell; fda-cdx only. Undated rows are left out and named in problems.

      --date-to <date_to>
          Last row date, YYYY-MM-DD.
          Inclusive newest date in an FDA companion row's device cell; fda-cdx only.

      --decision-from <decision_from>
          First date, YYYY-MM-DD.
          Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --decision-to <decision_to>
          Last date, YYYY-MM-DD.
          Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --device-id <device_id>
          PMA or K identifier.
          Exact PMA application, application/supplement or source K identity.

      --drug-application <drug_application>
          NDA/BLA application.
          Cell-owned typed NDA/BLA application.

      --firm <firm>
          Recall firm phrase.
          The drug recall search's name for --manufacturer on FDA device recalls: the same recalling_firm phrase; fda-device-recall only.

      --gene <gene>
          Gene symbol, alias or previous symbol.
          Looked up in HGNC first; GTR gene_symbol is matched under the approved symbol.

      --gene-id <gene_id>
          Exact NCBI GeneID.
          Exact source GeneID, exclusive with gene symbol.

      --initiated-from <initiated_from>
          First date, YYYY-MM-DD.
          Inclusive initiation date, YYYY-MM-DD; FDA device recalls only.

      --initiated-to <initiated_to>
          Last date, YYYY-MM-DD.
          Inclusive initiation date, YYYY-MM-DD; FDA device recalls only.

      --intended-use <intended_use>
          Intended-use phrase.
          Phrase in FDA PMA ao_statement, the approval order's intended use; PMA only, as openFDA 510(k) has no intended-use text.

      --limit <limit>
          Five results by default; at most fifty source rows or product headers.

      --manufacturer <manufacturer>
          Manufacturer phrase.
          WHO manufacturer words, source FDA applicant (PMA/510(k)) or recalling_firm phrase.

      --marker <marker>
          WHO marker phrase.
          Exact whole-word phrase in WHO's Pathogen/Disease/Marker cell. WHO rows carry prequalification_year.

      --name <name>
          Source test or device name.
          Phrase in PMA trade_name, 510(k) device_name or recall product_description; text in GTR lab_test_name, ignoring letter case; hyphens and spaces in your text are optional. FDA CDx: whole name, any case, in a row's diagnostic or drug cell; name_match says which.

      --offset <offset>
          Zero-based source result offset.

      --prequalified-from <prequalified_from>
          WHO IVD year.
          First prequalification year included, YYYY; WHO publishes only the year.

      --prequalified-to <prequalified_to>
          WHO IVD year.
          Last prequalification year included, YYYY; WHO publishes only the year.

      --product-code <product_code>
          FDA product code.
          Exact source FDA product code; PMA, 510(k) and device recalls only.

      --regimen-partner <regimen_partner>
          FDA CDx regimen partner.
          Whole trade or generic name after FDA's combination wording. Rows label matches in matched.

      --sort <sort>
          Row order.
          Newest row date first over all matching rows, not one page; fda-cdx only. Without it rows keep FDA's order.

      --source <source>
          Source diagnostic source.
          Explicit source GTR, WHO IVD, FDA PMA, 510(k), companion or medical device recall discovery.

      --type <type>
          Source test_type.
          Exact source test_type value.

```

Search diagnostic laboratory tests and devices. FDA CDx rows of both tables start with row_date, diagnostic, indication, device and drug; individual-table rows add biomarker and biomarker_details. Sources: fda-510k, fda-cdx, fda-device-recall, fda-pma, gtr, who-ivd.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--aggregate`: Count by product code.
Also counts every matching record by FDA product code, up to openFDA's 1,000 codes, and says whether the counts sum to the total; fda-510k only, first page. Value form: string; example: --aggregate product-code; only with --source fda-510k.
- `--biomarker`: Biomarker name in a cell.
Whole name in the individual table's biomarker cell, any case, surrounding spaces ignored: PIK3CA matches "PIK3CA, AKT1, and PTEN", not PIK3CA2. A cell naming it only as "Not NAME", such as "Not MSI-High", is returned with biomarker_negated: true, kept whatever --fields names. The group table is not searched; problems name it as filter.unsupported. Value form: string; example: --biomarker PD-L1; only with --source fda-cdx.
- `--bundle-revision`: Stored bundle revision.
Immutable stored bundle revision retained by a continuation. Value form: string; example: --bundle-revision sha256:3eb93d3ba1a08b508955b0699d32042584fd8e0c805c72f7eeb470ef04ba959a.
- `--classification`: FDA recall class.
Source enforcement classification; FDA device recalls only. Selects enforcement records, which carry no product code. Value form: string; example: --classification 'Class I'; only with --source fda-device-recall.
- `--classification-name`: FDA classification name phrase.
Phrase in openFDA's 510(k) openfda.device_name, FDA's name for the product code's device type, not the submitted device_name --name matches; 510(k) only. Value form: string; example: --classification-name cell-free; only with --source fda-510k.
- `--condition`: Condition name text (gtr only).
Text in GTR condition_identifiers, the test's condition names, matched like the GTR --name. Value form: string; example: --condition 'non-small cell'; only with --source gtr.
- `--condition-id`: Exact MedGen:CUI.
Exact MedGen:CUI identifier only; with a gene, tests that list both. Value form: string; example: --condition-id MedGen:C2676676; only with --source gtr.
- `--date-from`: First row date, YYYY-MM-DD.
Inclusive newest date in an FDA companion row's device cell; fda-cdx only. Undated rows are left out and named in problems. Value form: string; example: --date-from 2026-07-01; only with --source fda-cdx.
- `--date-to`: Last row date, YYYY-MM-DD.
Inclusive newest date in an FDA companion row's device cell; fda-cdx only. Value form: string; example: --date-to 2026-07-31; only with --source fda-cdx.
- `--decision-from`: First date, YYYY-MM-DD.
Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only. Value form: string; example: --decision-from 2017-11-30; only with --source fda-pma or fda-510k.
- `--decision-to`: Last date, YYYY-MM-DD.
Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only. Value form: string; example: --decision-to 2017-11-30; only with --source fda-pma or fda-510k.
- `--device-id`: PMA or K identifier.
Exact PMA application, application/supplement or source K identity. Value form: string; example: --device-id P200010/S026; only with --source fda-cdx.
- `--drug-application`: NDA/BLA application.
Cell-owned typed NDA/BLA application. Value form: string; example: --drug-application NDA208065; only with --source fda-cdx.
- `--firm`: Recall firm phrase.
The drug recall search's name for --manufacturer on FDA device recalls: the same recalling_firm phrase; fda-device-recall only. Value form: string; example: --firm Abbott; only with --source fda-device-recall.
- `--gene`: Gene symbol, alias or previous symbol.
Looked up in HGNC first; GTR gene_symbol is matched under the approved symbol. Value form: string; example: --gene BRCA1; only with --source gtr.
- `--gene-id`: Exact NCBI GeneID.
Exact source GeneID, exclusive with gene symbol. Value form: string; example: --gene-id 1956; only with --source gtr.
- `--initiated-from`: First date, YYYY-MM-DD.
Inclusive initiation date, YYYY-MM-DD; FDA device recalls only. Value form: string; example: --initiated-from 2024-01-01; only with --source fda-device-recall.
- `--initiated-to`: Last date, YYYY-MM-DD.
Inclusive initiation date, YYYY-MM-DD; FDA device recalls only. Value form: string; example: --initiated-to 2024-12-31; only with --source fda-device-recall.
- `--intended-use`: Intended-use phrase.
Phrase in FDA PMA ao_statement, the approval order's intended use; PMA only, as openFDA 510(k) has no intended-use text. Value form: string; example: --intended-use cell-free; only with --source fda-pma.
- `--limit`: Five results by default; at most fifty source rows or product headers. Value form: integer; example: --limit 50.
- `--manufacturer`: Manufacturer phrase.
WHO manufacturer words, source FDA applicant (PMA/510(k)) or recalling_firm phrase. Value form: string; example: --manufacturer 'Foundation Medicine'; only with --source who-ivd, fda-pma, fda-510k or fda-device-recall.
- `--marker`: WHO marker phrase.
Exact whole-word phrase in WHO's Pathogen/Disease/Marker cell. WHO rows carry prequalification_year. Value form: string; example: --marker HIV; only with --source who-ivd.
- `--name`: Source test or device name.
Phrase in PMA trade_name, 510(k) device_name or recall product_description; text in GTR lab_test_name, ignoring letter case; hyphens and spaces in your text are optional. FDA CDx: whole name, any case, in a row's diagnostic or drug cell; name_match says which. Value form: string; example: --name 'FoundationOne CDx'; only with --source gtr, fda-pma, fda-510k, fda-device-recall or fda-cdx.
- `--offset`: Zero-based source result offset. Value form: integer; example: --offset 5.
- `--prequalified-from`: WHO IVD year.
First prequalification year included, YYYY; WHO publishes only the year. Value form: string; example: --prequalified-from 2023; only with --source who-ivd.
- `--prequalified-to`: WHO IVD year.
Last prequalification year included, YYYY; WHO publishes only the year. Value form: string; example: --prequalified-to 2023; only with --source who-ivd.
- `--product-code`: FDA product code.
Exact source FDA product code; PMA, 510(k) and device recalls only. Value form: string; example: --product-code 'FRN?'; only with --source fda-pma, fda-510k or fda-device-recall.
- `--regimen-partner`: FDA CDx regimen partner.
Whole trade or generic name after FDA's combination wording. Rows label matches in matched. Value form: string; example: --regimen-partner PALBOCICLIB; only with --source fda-cdx.
- `--sort`: Row order.
Newest row date first over all matching rows, not one page; fda-cdx only. Without it rows keep FDA's order. Value form: string; example: --sort date; only with --source fda-cdx.
- `--source`: Source diagnostic source.
Explicit source GTR, WHO IVD, FDA PMA, 510(k), companion or medical device recall discovery. Value form: string; example: --source gtr.
- `--type`: Source test_type.
Exact source test_type value. Value form: string; example: --type Research; only with --source gtr.

## biomcp search adverse-event

```text
Search five report headers by default. MAUDE accepts device text or a manufacturer, product-code, problem or event-type filter. One report may list several devices; filters may match different devices. VAERS accepts MMR, COVID19, COVID-19 vaccine or one exact qualified source influenza code, matched without case; use influenza to list codes and labels. Tables remain separate and are never summed. One report may list several vaccines. VAERS returns five reported symptom rows by default; seriousness and age select independent tables. Counts are reports, not people. Reports do not show that a vaccine caused an event and cannot measure risk or compare vaccine safety.

Usage: biomcp search adverse-event [OPTIONS] [text] [section]

Arguments:
  [text]
          Drug, device or vaccine.
          FAERS drug name, searched with the drug's other names unless --exact-term; MAUDE device phrase or exact supported VAERS vaccine, both searched as typed.

  [section]
          VAERS table; help search adverse-event

Options:
      --aggregate <aggregate>
          Report counts.
          reactions: FAERS reaction-term buckets; needs MedDRA. received-year or received-month: FAERS or MAUDE reports per FDA receipt period between --received-from and --received-to, same names and filters as the search; partly covered periods are marked partial. Counts are reports, not rates or causes. Requires offset zero.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --drug <drug>...
          FAERS drug names; OR.
          FAERS: repeat --drug to OR names. Each value takes one name. Other filters AND with the name group. FAERS_QUERY_MAX_BYTES caps the escaped query at 4096 bytes.

      --drug-role <drug_role>
          FAERS drug role.
          Any (default) counts all roles, including concomitant. Suspect checks whole names on suspect entries. Narrow by receipt date. Report searches only for suspect.

      --event-type <event_type>
          MAUDE event type.
          MAUDE report event type on source event_type: malfunction, injury, death or other. Reports with an empty or "No answer provided" event type match no value and fall outside every event-type count.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --exact-term[=<exact_term>]
          Search typed drug names only.
          FAERS searches other names by default. This keeps the typed names, as MAUDE and VAERS always do.

          [default: false]
          [possible values: true, false]

      --limit <limit>
          Report headers, reaction terms or VAERS rows; default five.

      --manufacturer <manufacturer>
          MAUDE manufacturer.
          MAUDE manufacturer phrase on device.manufacturer_d_name. A report may list several devices; filters may match different devices.

      --name-snapshot <name_snapshot>
          FAERS name snapshot.
          Keep the returned FAERS name resolution and filters.

      --offset <offset>
          Report row offset; counts need zero. VAERS needs its snapshot.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --problem <problem>
          MAUDE product problem.
          MAUDE phrase on source product_problems.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --product-code <product_code>...
          MAUDE product codes; OR.
          MAUDE exact source device.device_report_product_code; repeated codes join with OR.

      --reaction <reaction>
          FAERS MedDRA phrase.
          FAERS MedDRA term phrase match, not exact equality.

      --received-from <received_from>
          First date, YYYY-MM[-DD].
          Inclusive FAERS or MAUDE FDA receipt lower bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year starts on its first day.

      --received-to <received_to>
          Last date, YYYY-MM[-DD].
          Inclusive FAERS or MAUDE FDA receipt upper bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year ends on its last day.

      --serious <serious>
          FAERS seriousness flag.
          FAERS report flag: any uses the source seriousness flag; the specific flags can overlap. Never a reaction outcome.

      --snapshot <snapshot>
          VAERS snapshot.
          Retained VAERS table for source-free continuation.

      --sort <sort>
          VAERS order.
          reports sorts the whole table by decreasing event count, preserving source order for ties. Default: source order (alphabetical for symptoms).

      --source <source>
          Source; default FAERS.
          VAERS requires an exact supported vaccine name.

```

Search drug, device and vaccine adverse events. Sources: faers, maude, vaers.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--aggregate`: Report counts.
reactions: FAERS reaction-term buckets; needs MedDRA. received-year or received-month: FAERS or MAUDE reports per FDA receipt period between --received-from and --received-to, same names and filters as the search; partly covered periods are marked partial. Counts are reports, not rates or causes. Requires offset zero. Value form: string; example: --aggregate reactions.
- `--drug`: FAERS drug names; OR.
FAERS: repeat --drug to OR names. Each value takes one name. Other filters AND with the name group. FAERS_QUERY_MAX_BYTES caps the escaped query at 4096 bytes. Value form: repeatable values (repeat the flag); example: --drug "synthetic\\B".
- `--drug-role`: FAERS drug role.
Any (default) counts all roles, including concomitant. Suspect checks whole names on suspect entries. Narrow by receipt date. Report searches only for suspect. Value form: string; example: --drug-role suspect.
- `--event-type`: MAUDE event type.
MAUDE report event type on source event_type: malfunction, injury, death or other. Reports with an empty or "No answer provided" event type match no value and fall outside every event-type count. Value form: string; example: --event-type malfunction.
- `--exact-term`: Search typed drug names only.
FAERS searches other names by default. This keeps the typed names, as MAUDE and VAERS always do. Value form: boolean; example: --exact-term.
- `--limit`: Report headers, reaction terms or VAERS rows; default five. Value form: integer; example: --limit 1.
- `--manufacturer`: MAUDE manufacturer.
MAUDE manufacturer phrase on device.manufacturer_d_name. A report may list several devices; filters may match different devices. Value form: string; example: --manufacturer 'Synthetic maker'.
- `--name-snapshot`: FAERS name snapshot.
Keep the returned FAERS name resolution and filters. Value form: string; example: --name-snapshot <name-snapshot> (syntax; replace the placeholder with your retained value).
- `--offset`: Report row offset; counts need zero. VAERS needs its snapshot. Value form: integer; example: --offset 0.
- `--problem`: MAUDE product problem.
MAUDE phrase on source product_problems. Value form: string; example: --problem 'Synthetic problem'.
- `--product-code`: MAUDE product codes; OR.
MAUDE exact source device.device_report_product_code; repeated codes join with OR. Value form: repeatable values (repeat the flag); example: --product-code ABC.
- `--reaction`: FAERS MedDRA phrase.
FAERS MedDRA term phrase match, not exact equality. Value form: string; example: --reaction 'synthetic reaction'.
- `--received-from`: First date, YYYY-MM[-DD].
Inclusive FAERS or MAUDE FDA receipt lower bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year starts on its first day. Value form: string; example: --received-from 2024-01-01.
- `--received-to`: Last date, YYYY-MM[-DD].
Inclusive FAERS or MAUDE FDA receipt upper bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year ends on its last day. Value form: string; example: --received-to 2024-12-31.
- `section`: VAERS table.
Form: search adverse-event TEXT SECTION; not --section.
- `--serious`: FAERS seriousness flag.
FAERS report flag: any uses the source seriousness flag; the specific flags can overlap. Never a reaction outcome. Value form: string; example: --serious death.
- `--snapshot`: VAERS snapshot.
Retained VAERS table for source-free continuation. Value form: string; example: --snapshot <snapshot> (syntax; replace the placeholder with your retained value).
- `--sort`: VAERS order.
reports sorts the whole table by decreasing event count, preserving source order for ties. Default: source order (alphabetical for symptoms). Value form: string; example: --sort reports; only with --source vaers.
- `--source`: Source; default FAERS.
VAERS requires an exact supported vaccine name. Value form: string; example: --source faers.
- `text`: Drug, device or vaccine.
FAERS drug name, searched with the drug's other names unless --exact-term; MAUDE device phrase or exact supported VAERS vaccine, both searched as typed.
Form: search adverse-event TEXT SECTION; not --text.

Independent VAERS table; omitted means reported symptoms.

- `symptoms`: Source reported symptom rows.
- `seriousness`: Reports classified by source seriousness.
- `age`: Source age groups.

## biomcp search disease

```text
Search by text, SEER site name, or HPO annotations.

Usage: biomcp search disease [OPTIONS] [text]

Arguments:
  [text]
          Search text or optional SEER site name.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --hpo-release <hpo_release>
          HPO tag (vYYYY-MM-DD). Omit for latest. Example: --hpo-release v2026-12-09.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Rows per page.

      --offset <offset>
          Row offset.

      --ontology <ontology>
          OLS ontology, default MONDO.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --phenotype <phenotype>
          Each HPO ID or a descendant must have a positive annotation.

          Example: biomcp search disease --source hpo --phenotype HP:0001083.

      --source <source>
          HPO for --phenotype, OLS by default, SEER for sites.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search diseases and their identifiers. Sources: hpo, ols, seer.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--hpo-release`: HPO tag (vYYYY-MM-DD). Omit for latest. Value form: string; example: --hpo-release v2026-12-09.
- `--limit`: Rows per page. Value form: integer; example: --limit 1.
- `--offset`: Row offset. Value form: integer; example: --offset 1.
- `--ontology`: OLS ontology, default MONDO. Value form: string; example: --ontology mondo.
- `--phenotype`: Each HPO ID or a descendant must have a positive annotation.

Value form: repeatable values (repeat the flag); example: biomcp search disease --source hpo --phenotype HP:0001083.
- `--source`: HPO for --phenotype, OLS by default, SEER for sites. Value form: string; example: --source seer.
- `text`: Search text or optional SEER site name.
Form: search disease TEXT; not --text.

## biomcp search drug

```text
Search one drug source. FDA drug recalls accept a name or source firm, classification, status, reason and initiation dates; counts are recall records. WHO prequalification accepts a name, area or date range. openFDA labels also accept exact indication or mechanism wording. Drugs@FDA accepts a name, applicant or approval dates. FDA signals take a drug or report text. FDA withdrawals take a drug, indication or withdrawal date (YYYY, YYYY-MM or YYYY-MM-DD). Purple Book takes a proprietary name, proper name or BLA and lists FDA licenses.

Usage: biomcp search drug [OPTIONS] [query]

Arguments:
  [query]
          Drug name or text. FDA signals match report text. FDA withdrawals match indications or dates (YYYY, YYYY-MM or YYYY-MM-DD).
          Optional for safety communications or with recall, WHO, label, applicant or approval date filters.
          Labels and Drugs@FDA try exact names, then words. Labels also search label text.
          Recall aliases keep display names.
          Safety communications match titles, linked names and text.
          Zero matches does not establish that FDA issued no communication about this drug.
          FDA index: https://www.fda.gov/drugs/drug-safety-and-availability/drug-safety-communications

Options:
      --applicant <applicant>
          Case-insensitive sponsor_name prefix. Matches listed sponsors. A drug name narrows results.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --application-type <application_type>
          Filter by application type. For example, nda,bla excludes generics (ANDA).
          On openFDA labels, matching labels with no application numbers follow marked not-stated.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --approved-from <approved_from>
          Earliest original_approval (inclusive, YYYY, YYYY-MM or YYYY-MM-DD). Counts matches in range.
          Without a name or applicant, lists every approval in range, newest first.

      --approved-to <approved_to>
          Latest original_approval. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --classification <classification>
          FDA recall classification.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --device <device>
          FDA presentation device. Ignores case.

      --exact-term[=<exact_term>]
          Use only typed text. Name widening applies to labels, Drugs@FDA, FDA recalls and safety communications, and EMA.

          [default: false]
          [possible values: true, false]

      --firm <firm>
          Exact phrase in the published recall firm name.

      --indication <indication>
          Exact Indications and Usage wording. No disease synonyms. Drug names narrow results.

      --initiated-from <initiated_from>
          Earliest recall initiation day, inclusive (YYYY-MM-DD).

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --initiated-to <initiated_to>
          Latest recall initiation day, inclusive (YYYY-MM-DD).

      --limit <limit>
          Rows per page. Purple Book product summaries always return the full roster.

      --mechanism-of-action <mechanism_of_action>
          Exact Mechanism of Action wording. No synonyms or drug class inference.

      --name-selector <name_selector>
          ChEMBL name to match. Default: preferred name.

      --name-snapshot <name_snapshot>
          Reuse the first page’s name token with unchanged filters.

      --offset <offset>
          Rows to skip. Purple Book applies this only to presentation rows.

      --prequalified-from <prequalified_from>
          First WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).

      --prequalified-to <prequalified_to>
          Last WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).

      --presentations[=<presentations>]
          Return presentation rows, as do --strength and --device.

          [default: false]
          [possible values: true, false]

      --reason <reason>
          Recall reason phrase.

      --sort <sort>
          Drugs@FDA order. newest uses the latest submission status date, including supplements.
          original-approval uses original_approval. Recent first, then application number, with undated last. Default: FDA order.

      --source <source>
          Drug source. An empty name search may retry names from other sources.

      --status <status>
          Exact recall status.

      --strength <strength>
          FDA presentation strength. Ignores case and spaces.

      --therapeutic-area <therapeutic_area>
          WHO therapeutic area. Match whole words, ignoring case (e.g. Oncology).

```

Search drugs and medicines by name, source label indication or mechanism of action. Sources: chembl, civic, ddinter, drugsfda, ema, fda-drug-recall, fda-dsc, fda-safety-signals, fda-withdrawn-approvals, mychem, openfda-label, opentargets, purple-book, who-eml, who-pq.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--applicant`: Case-insensitive sponsor_name prefix. Matches listed sponsors. A drug name narrows results. Value form: string; example: 'ALNYLAM PHARMS INC'; only with --source drugsfda.
- `--application-type`: Filter by application type. For example, nda,bla excludes generics (ANDA).
On openFDA labels, matching labels with no application numbers follow marked not-stated. Value form: repeatable values (repeat the flag); example: 'nda,bla'; only with --source openfda-label or drugsfda.
- `--approved-from`: Earliest original_approval (inclusive, YYYY, YYYY-MM or YYYY-MM-DD). Counts matches in range.
Without a name or applicant, lists every approval in range, newest first. Value form: string; example: 2026-11-23; only with --source drugsfda.
- `--approved-to`: Latest original_approval. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: 2026-11-24; only with --source drugsfda.
- `--classification`: FDA recall classification. Value form: string; example: 'Class II'; only with --source fda-drug-recall.
- `--device`: FDA presentation device. Ignores case. Value form: string; example: Autoinjector; only with --source purple-book.
- `--exact-term`: Use only typed text. Name widening applies to labels, Drugs@FDA, FDA recalls and safety communications, and EMA. Value form: boolean; example: --exact-term.
- `--firm`: Exact phrase in the published recall firm name. Value form: string; example: Apotex; only with --source fda-drug-recall.
- `--indication`: Exact Indications and Usage wording. No disease synonyms. Drug names narrow results. Value form: string; example: melanoma; only with --source openfda-label.
- `--initiated-from`: Earliest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-01-01; only with --source fda-drug-recall.
- `--initiated-to`: Latest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-12-31; only with --source fda-drug-recall.
- `--limit`: Rows per page. Purple Book product summaries always return the full roster. Value form: integer; example: 1.
- `--mechanism-of-action`: Exact Mechanism of Action wording. No synonyms or drug class inference. Value form: string; example: CD3; only with --source openfda-label.
- `--name-selector`: ChEMBL name to match. Default: preferred name. Value form: string; example: preferred; only with --source chembl.
- `--name-snapshot`: Reuse the first page’s name token with unchanged filters. Value form: string; example: <name-snapshot> (syntax; replace the placeholder with your retained value).
- `--offset`: Rows to skip. Purple Book applies this only to presentation rows. Value form: integer; example: --offset 1.
- `--prequalified-from`: First WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: 2020; only with --source who-pq.
- `--prequalified-to`: Last WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: --prequalified-to 2020; only with --source who-pq.
- `--presentations`: Return presentation rows, as do --strength and --device. Value form: boolean; example: --presentations; only with --source purple-book.
- `query`: Drug name or text. FDA signals match report text. FDA withdrawals match indications or dates (YYYY, YYYY-MM or YYYY-MM-DD).
Optional for safety communications or with recall, WHO, label, applicant or approval date filters.
Labels and Drugs@FDA try exact names, then words. Labels also search label text.
Recall aliases keep display names.
Safety communications match titles, linked names and text.
Zero matches does not establish that FDA issued no communication about this drug.
FDA index: https://www.fda.gov/drugs/drug-safety-and-availability/drug-safety-communications
Form: search drug QUERY; not --query.
- `--reason`: Recall reason phrase. Value form: string; example: 'Lack of Sterility Assurance'; only with --source fda-drug-recall.
- `--sort`: Drugs@FDA order. newest uses the latest submission status date, including supplements.
original-approval uses original_approval. Recent first, then application number, with undated last. Default: FDA order. Value form: string; example: newest; only with --source drugsfda.
- `--source`: Drug source. An empty name search may retry names from other sources. Value form: string; example: ema.
- `--status`: Exact recall status. Value form: string; example: Ongoing; only with --source fda-drug-recall.
- `--strength`: FDA presentation strength. Ignores case and spaces. Value form: string; example: 50MG/ML; only with --source purple-book.
- `--therapeutic-area`: WHO therapeutic area. Match whole words, ignoring case (e.g. Oncology). Value form: string; example: oncology; only with --source who-pq.

## biomcp search gene

```text
Search genes by text, cytoband, or their intersection, with ClinGen dosage regions that match.

Usage: biomcp search gene [OPTIONS] [query]

Arguments:
  [query]
          Words matched against symbols, previous symbols, aliases and names; a ClinGen ISCA ID, such as ISCA-37400, returns that region.

Options:
      --band <band>
          A cytoband prefix. Also lists ClinGen dosage regions whose band span contains it, such as 15q12 in 15q11.2-q13.1.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Number of results per page.

      --locus-group <locus_group>
          Optional HGNC locus group intersected with the selector.

      --offset <offset>
          Number of results to skip.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --region <region>
          A GRCh38 interval, such as chr16:29600000-30200000. Selects overlapping ClinGen dosage regions; it adds no genes.

      --regions-only[=<regions_only>]
          Return only the ClinGen dosage regions that the band, interval or ISCA ID matches, without gene rows.

          [default: false]
          [possible values: true, false]

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search human genes by name, identifier or cytoband, and ClinGen dosage regions by cytoband or GRCh38 interval. Sources: clingen, hgnc.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--band`: A cytoband prefix. Also lists ClinGen dosage regions whose band span contains it, such as 15q12 in 15q11.2-q13.1. Value form: string; example: --band 9p21.3.
- `--limit`: Number of results per page. Value form: integer; example: --limit 50.
- `--locus-group`: Optional HGNC locus group intersected with the selector. Value form: string; example: --locus-group pseudogene.
- `--offset`: Number of results to skip. Value form: integer; example: --offset 24.
- `query`: Words matched against symbols, previous symbols, aliases and names; a ClinGen ISCA ID, such as ISCA-37400, returns that region.
Form: search gene QUERY; not --query.
- `--region`: A GRCh38 interval, such as chr16:29600000-30200000. Selects overlapping ClinGen dosage regions; it adds no genes. Value form: string; example: --region chr16:29600000-29700000.
- `--regions-only`: Return only the ClinGen dosage regions that the band, interval or ISCA ID matches, without gene rows. Value form: boolean; example: --regions-only.

## biomcp search article

```text
Checked search selectors and pool cursor.

Usage: biomcp search article [OPTIONS] [text]

Arguments:
  [text]
          Source search words.
          Words sent to each named source in its default fields; unsupported by LitVar, which requires a variant selector.

Options:
      --affiliation <affiliation>
          PubMed/Europe PMC affiliation words.
          PubMed and Europe PMC only: author affiliation words, such as an institution, sent to the source's affiliation field as one phrase.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --author <author>
          PubMed/Europe PMC author words.
          PubMed and Europe PMC only: author words sent to the source's author field.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --disease <disease>
          Disease words.
          Available for command sources except LitVar.

      --drug <drug>
          Drug words.
          Available for command sources except LitVar.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --exact-term[=<exact_term>]
          Search the typed drug term without resolving its other names.

          [default: false]
          [possible values: true, false]

      --gene <gene>
          Gene symbol or ID.
          Gene input; PubMed resolves it through HGNC.

      --journal <journal>
          PubMed/Europe PMC journal words.
          PubMed and Europe PMC only: journal words sent to the source's journal field.

      --license-lookup[=<license_lookup>]
          Read licences from Europe PMC.
          Also ask Europe PMC for each row's licence and open-access flag; slow, often several seconds.

          [default: false]
          [possible values: true, false]

      --limit <limit>
          Maximum page length.

      --no-access-lookup[=<no_access_lookup>]
          Skip the open-access lookup.
          Do not ask NCBI which rows are in PubMed Central's open-access subset.

          [default: false]
          [possible values: true, false]

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --no-preprints[=<no_preprints>]
          Exclude preprints.
          PubMed and Europe PMC only: exclude preprints using the source's own filter.

          [default: false]
          [possible values: true, false]

      --offset <offset>
          Number of pool items to skip.

      --open-access[=<open_access>]
          Source open access.
          PubMed, Europe PMC and Semantic Scholar only: require source open access; Semantic Scholar means a public PDF.

          [default: false]
          [possible values: true, false]

      --pool <pool>
          Stable result snapshot.
          Stable snapshot from an earlier response.

      --exclude-retracted


      --include-retracted


      --since <since>
          First publication date.
          PubMed, Europe PMC and Semantic Scholar only: inclusive lower publication-date bound; PubMed matches electronic or print date.

      --sort <sort>
          rank, date or citations.
          rank (default): source order; several sources take turns; source search cost.
          date: source search cost; PubMed means date added and Europe PMC means newest first; other sources refuse it.
          citations: most cited first across the whole pool; adds iCite calls, about 1 s per 1,000 PMIDs.
          All sources support citations.

      --source <source>
          Sources; default pubmed.
          Sources to search in caller order, comma separated. Default: pubmed.
          Several sources take turns, remove duplicates and show every source rank.
          pubmed: keywords with PubMed MeSH mapping; dropped words appear as notices.
          europepmc: words in open full text and preprints; incidental mentions are possible.
          litvar: exact variant publications; requires --variant and a protein change needs --gene; unresolved inputs return candidates.
          semantic-scholar: broad discovery; a shared keyless pool may return 429; an optional free key raises the limit.
          litsense: sentence resemblance on plain unquoted phrases (30% word overlap, not exact match; unrelated hits and timeouts are possible).
          pubtator: entity and word search including full text; needs the right entity ID; --gene uses HGNC Entrez identity and cannot run without that join.

      --type <type>
          Publication type.
          PubMed and Europe PMC only: source publication-type filter.

      --until <until>
          Last publication date.
          PubMed, Europe PMC and Semantic Scholar only: inclusive upper publication-date bound; PubMed matches electronic or print date.

      --variant <variant>
          Variant words.

  -q, --query <query_alias>
          Alias for positional article text.

```

Search research articles and biomedical papers. Sources: europepmc, litsense, litvar, pubmed, pubtator, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--affiliation`: PubMed/Europe PMC affiliation words.
PubMed and Europe PMC only: author affiliation words, such as an institution, sent to the source's affiliation field as one phrase. Value form: string; example: --affiliation 'Dana-Farber Cancer Institute'.
- `--author`: PubMed/Europe PMC author words.
PubMed and Europe PMC only: author words sent to the source's author field. Value form: string; example: --author Carpten.
- `--disease`: Disease words.
Available for command sources except LitVar. Value form: string; example: --disease meningioma.
- `--drug`: Drug words.
Available for command sources except LitVar. Value form: string; example: --drug 'drug words'.
- `--exact-term`: Search the typed drug term without resolving its other names. Value form: boolean; example: --exact-term.
- `--gene`: Gene symbol or ID.
Gene input; PubMed resolves it through HGNC. Value form: string; example: --gene EGFR.
- `--journal`: PubMed/Europe PMC journal words.
PubMed and Europe PMC only: journal words sent to the source's journal field. Value form: string; example: --journal 'journal words'.
- `--license-lookup`: Read licences from Europe PMC.
Also ask Europe PMC for each row's licence and open-access flag; slow, often several seconds. Value form: boolean; example: --license-lookup.
- `--limit`: Maximum page length. Value form: integer; example: --limit 5.
- `--no-access-lookup`: Skip the open-access lookup.
Do not ask NCBI which rows are in PubMed Central's open-access subset. Value form: boolean; example: --no-access-lookup.
- `--no-preprints`: Exclude preprints.
PubMed and Europe PMC only: exclude preprints using the source's own filter. Value form: boolean; example: --no-preprints.
- `--offset`: Number of pool items to skip. Value form: integer; example: --offset 5.
- `--open-access`: Source open access.
PubMed, Europe PMC and Semantic Scholar only: require source open access; Semantic Scholar means a public PDF. Value form: boolean; example: --open-access; only with --source pubmed, europepmc or semantic-scholar.
- `--pool`: Stable result snapshot.
Stable snapshot from an earlier response. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--exclude-retracted`: Retraction filter.
Include retracted papers by default. Exclusion is supported only by PubMed and Europe PMC. Value form: boolean; example: --exclude-retracted.
- `--include-retracted`: Same field as --exclude-retracted; sets it to include. Value form: boolean; example: --include-retracted.
- `--since`: First publication date.
PubMed, Europe PMC and Semantic Scholar only: inclusive lower publication-date bound; PubMed matches electronic or print date. Value form: string; example: --since 2024; only with --source pubmed, europepmc or semantic-scholar.
- `--sort`: rank, date or citations.
rank (default): source order; several sources take turns; source search cost.
date: source search cost; PubMed means date added and Europe PMC means newest first; other sources refuse it.
citations: most cited first across the whole pool; adds iCite calls, about 1 s per 1,000 PMIDs.
All sources support citations. Value form: string; example: --sort date.
- `--source`: Sources; default pubmed.
Sources to search in caller order, comma separated. Default: pubmed.
Several sources take turns, remove duplicates and show every source rank.
pubmed: keywords with PubMed MeSH mapping; dropped words appear as notices.
europepmc: words in open full text and preprints; incidental mentions are possible.
litvar: exact variant publications; requires --variant and a protein change needs --gene; unresolved inputs return candidates.
semantic-scholar: broad discovery; a shared keyless pool may return 429; an optional free key raises the limit.
litsense: sentence resemblance on plain unquoted phrases (30% word overlap, not exact match; unrelated hits and timeouts are possible).
pubtator: entity and word search including full text; needs the right entity ID; --gene uses HGNC Entrez identity and cannot run without that join. Value form: repeatable values (repeat the flag); example: --source europepmc.
- `text`: Source search words.
Words sent to each named source in its default fields; unsupported by LitVar, which requires a variant selector.
Form: search article TEXT; not --text.
- `--type`: Publication type.
PubMed and Europe PMC only: source publication-type filter. Value form: string; example: --type review.
- `--until`: Last publication date.
PubMed, Europe PMC and Semantic Scholar only: inclusive upper publication-date bound; PubMed matches electronic or print date. Value form: string; example: --until 2025; only with --source pubmed, europepmc or semantic-scholar.
- `--variant`: Variant words. Value form: string; example: --variant rs121434592.
- `--query`: Alias for positional article text. Value form: string; example: --query <query> (syntax; replace the placeholder with your retained value).

## biomcp search trial

```text
Search ClinicalTrials.gov or keyed NCI with source counts. NCI --facility matches exact organization names; a listed site is not necessarily enrolling.

Usage: biomcp search trial [OPTIONS] [query]

Arguments:
  [query]
          Trial text.
          ClinicalTrials.gov general text. Total counts its matches. Use --acronym or --official-title to search those fields.

Options:
      --acronym <acronym>
          Acronym.
          ClinicalTrials.gov only: search the registry acronym field.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --age <age>
          Age in years.
          ClinicalTrials.gov only; unstated source bounds count as no limit.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --arms-for <arms_for>
          Arms.
          ClinicalTrials.gov only. Exact intervention name or alias, ignoring case.

      --biomarker-code <biomarker_code>
          NCIt code.
          NCI only: exact biomarker in trial criteria such as C96022 (CD274 Gene, PD-L1). Does not establish positivity or eligibility.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --biomarker-use <biomarker_use>
          NCI criterion.
          Filter by NCI's source inclusion or exclusion criterion. Check each result's biomarker entry and reported problems.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --condition <condition>...
          Disease; NCI needs NCIt.
          Conditions joined with OR. NCI needs NCIt codes such as C3224 (melanoma); use --condition-id for MONDO or DOID identifiers.

      --condition-id <condition_id>
          Condition ID.
          MyDisease resolves exact MONDO or DOID CURIEs. NCI also takes codes such as NCIT:C3224 (melanoma).

      --count-only[=<count_only>]
          Total.
          Source total only; no returned study rows.

          [default: false]
          [possible values: true, false]

      --country <country>...
          Country label.
          Exact ClinicalTrials.gov country label; repeat for OR. Trials must list a site in a named country. NCI uses its source country filter.

      --criteria <criteria>
          Criteria text.
          ClinicalTrials.gov only: search registry eligibility text with other variant spellings; no eligibility judgment.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --distance <distance>
          Radius.
          ClinicalTrials.gov only: supply units (mi or km).

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --exact-condition[=<exact_condition>]
          Exact condition.
          Registry match is case-sensitive; BioMCP also searches other letter cases and names them. Support is partial.

          [default: false]
          [possible values: true, false]

      --exact-term[=<exact_term>]
          Exact terms.
          Search typed drug names and variant text as written, without other names or spellings.

          [default: false]
          [possible values: true, false]

      --facility <facility>
          Facility.
          Facility phrase; ClinicalTrials.gov broadens after zero exact matches. NCI matches exact names. Cannot combine with radius.

      --gene <gene>
          Gene symbol/ID.
          ClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment.

      --has-results[=<has_results>]
          Posted results.
          ClinicalTrials.gov only: require posted source results. Each row carries has_results.

          [default: false]
          [possible values: true, false]

      --id <id>
          NCT ID.
          ClinicalTrials.gov only: exact ID, combined with other filters.

      --intervention <intervention>...
          Intervention.
          ClinicalTrials.gov only: repeat to join alternatives with OR.

      --keyword <keyword>...
          Text; OR.
          Repeat for ClinicalTrials.gov general text alternatives joined with OR; different filters combine with AND. NCI accepts one keyword.

      --lat <lat>
          Latitude.
          ClinicalTrials.gov only: radius center latitude in degrees.

      --limit <limit>
          Page size.
          Headers per page; NCI applies its own lower publisher limit.

      --lon <lon>
          Longitude.
          ClinicalTrials.gov only: radius center longitude in degrees.

      --next-page <next_page>
          Page token.
          ClinicalTrials.gov: follow the returned token, selectors and offset unchanged; unbound tokens need a fresh first page.

      --official-title <official_title>
          Official title text.
          ClinicalTrials.gov only: search the registry official title field.

      --offset <offset>
          Rows to skip.
          Zero-based first row. ClinicalTrials.gov reaches at most 5000 by offset, reading the live registry each time; --next-page goes deeper and keeps pages consistent.

      --phase <phase>
          Source phase.
          ClinicalTrials.gov: 1–4, early-1, not-applicable, 1/2, 2/3 or PHASE3-style labels. 1–3 include combined phases. NCI: NA, 0, I, I_II, II, II_III, III, IV.

      --sex <sex>
          Sex.
          ClinicalTrials.gov only: registry sex facet.

      --site-count[=<site_count>]
          Site count.
          ClinicalTrials.gov only: instead of rows, the --limit facilities in the most matched trials, read over every page; names counted as registered, never merged.

          [default: false]
          [possible values: true, false]

      --source <source>
          clinicaltrials/nci.
          Explicit source; defaults to ClinicalTrials.gov and never falls back.

      --sponsor <sponsor>
          Sponsor.
          ClinicalTrials.gov only. Lead name by default. Zero hits broaden. Rare lead matches may suggest a spelling.

      --sponsor-role <sponsor_role>
          Sponsor role.
          ClinicalTrials.gov only: lead (default) or any, which adds collaborators; needs --sponsor.

      --sponsor-type <sponsor_type>
          Funding class.
          ClinicalTrials.gov only: registry sponsor funding category; use --sponsor for a sponsor name.

      --status <status>
          Source status.
          Exact source status. NCI: Active, Administratively Complete, Approved, Closed to Accrual, Closed to Accrual and Intervention, Complete, INACTIVE, Enrolling by Invitation, Temporarily Closed to Accrual, Temporarily Closed to Accrual and Intervention, Withdrawn. ClinicalTrials.gov uses registry labels.

      --study-type <study_type>
          Study type.
          ClinicalTrials.gov only: exact registry study type.

      --updated-since <updated_since>
          First date.
          ClinicalTrials.gov only: first included registry update date.

      --updated-until <updated_until>
          Last date.
          ClinicalTrials.gov only: last included registry update date.

      --variant <variant>
          Variant text.
          ClinicalTrials.gov only: general text or criteria, with other spellings, and the codon with --gene; no eligibility judgment.

      --why-stopped <why_stopped>
          Stop words.
          ClinicalTrials.gov only: keep trials whose registry stop reason contains every word. Each row carries why_stopped.

```

Search clinical trials. Sources: ctgov, nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--acronym`: Acronym.
ClinicalTrials.gov only: search the registry acronym field. Value form: string; example: --acronym SURMOUNT.
- `--age`: Age in years.
ClinicalTrials.gov only; unstated source bounds count as no limit. Value form: integer; example: --age 18.
- `--arms-for`: Arms.
ClinicalTrials.gov only. Exact intervention name or alias, ignoring case. Value form: string; example: --arms-for MK-3475.
- `--biomarker-code`: NCIt code.
NCI only: exact biomarker in trial criteria such as C96022 (CD274 Gene, PD-L1). Does not establish positivity or eligibility. Value form: string; example: --biomarker-code C96022.
- `--biomarker-use`: NCI criterion.
Filter by NCI's source inclusion or exclusion criterion. Check each result's biomarker entry and reported problems. Value form: string; example: --biomarker-use inclusion.
- `--condition`: Disease; NCI needs NCIt.
Conditions joined with OR. NCI needs NCIt codes such as C3224 (melanoma); use --condition-id for MONDO or DOID identifiers. Value form: repeatable values (repeat the flag); example: --condition melanoma.
- `--condition-id`: Condition ID.
MyDisease resolves exact MONDO or DOID CURIEs. NCI also takes codes such as NCIT:C3224 (melanoma). Value form: string; example: --condition-id NCIT:C3224.
- `--count-only`: Total.
Source total only; no returned study rows. Value form: boolean; example: --count-only.
- `--country`: Country label.
Exact ClinicalTrials.gov country label; repeat for OR. Trials must list a site in a named country. NCI uses its source country filter. Value form: repeatable values (repeat the flag); example: --country 'United States'.
- `--criteria`: Criteria text.
ClinicalTrials.gov only: search registry eligibility text with other variant spellings; no eligibility judgment. Value form: string; example: --criteria 'exact criteria'.
- `--distance`: Radius.
ClinicalTrials.gov only: supply units (mi or km). Value form: string; example: --distance 50mi.
- `--exact-condition`: Exact condition.
Registry match is case-sensitive; BioMCP also searches other letter cases and names them. Support is partial. Value form: boolean; example: --exact-condition.
- `--exact-term`: Exact terms.
Search typed drug names and variant text as written, without other names or spellings. Value form: boolean; example: --exact-term.
- `--facility`: Facility.
Facility phrase; ClinicalTrials.gov broadens after zero exact matches. NCI matches exact names. Cannot combine with radius. Value form: string; example: --facility 'Dana-Farber Cancer Institute'.
- `--gene`: Gene symbol/ID.
ClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment. Value form: string; example: --gene BRAF.
- `--has-results`: Posted results.
ClinicalTrials.gov only: require posted source results. Each row carries has_results. Value form: boolean; example: --has-results.
- `--id`: NCT ID.
ClinicalTrials.gov only: exact ID, combined with other filters. Value form: string; example: --id NCT06952504.
- `--intervention`: Intervention.
ClinicalTrials.gov only: repeat to join alternatives with OR. Value form: repeatable values (repeat the flag); example: --intervention pembrolizumab.
- `--keyword`: Text; OR.
Repeat for ClinicalTrials.gov general text alternatives joined with OR; different filters combine with AND. NCI accepts one keyword. Value form: repeatable values (repeat the flag); example: --keyword survival.
- `--lat`: Latitude.
ClinicalTrials.gov only: radius center latitude in degrees. Value form: string; example: --lat 42.3601.
- `--limit`: Page size.
Headers per page; NCI applies its own lower publisher limit. Value form: integer; example: --limit 1.
- `--lon`: Longitude.
ClinicalTrials.gov only: radius center longitude in degrees. Value form: string; example: --lon -71.0589.
- `--next-page`: Page token.
ClinicalTrials.gov: follow the returned token, selectors and offset unchanged; unbound tokens need a fresh first page. Value form: string; example: --next-page <next-page> (syntax; replace the placeholder with your retained value).
- `--official-title`: Official title text.
ClinicalTrials.gov only: search the registry official title field. Value form: string; example: --official-title 'Reduction of Morbidity and Mortality'.
- `--offset`: Rows to skip.
Zero-based first row. ClinicalTrials.gov reaches at most 5000 by offset, reading the live registry each time; --next-page goes deeper and keeps pages consistent. Value form: integer; example: --offset 0.
- `--phase`: Source phase.
ClinicalTrials.gov: 1–4, early-1, not-applicable, 1/2, 2/3 or PHASE3-style labels. 1–3 include combined phases. NCI: NA, 0, I, I_II, II, II_III, III, IV. Value form: string; example: --phase 3.
- `query`: Trial text.
ClinicalTrials.gov general text. Total counts its matches. Use --acronym or --official-title to search those fields.
Form: search trial QUERY; not --query.
- `--sex`: Sex.
ClinicalTrials.gov only: registry sex facet. Value form: string; example: --sex ALL.
- `--site-count`: Site count.
ClinicalTrials.gov only: instead of rows, the --limit facilities in the most matched trials, read over every page; names counted as registered, never merged. Value form: boolean; example: --site-count.
- `--source`: clinicaltrials/nci.
Explicit source; defaults to ClinicalTrials.gov and never falls back. Value form: string; example: --source nci.
- `--sponsor`: Sponsor.
ClinicalTrials.gov only. Lead name by default. Zero hits broaden. Rare lead matches may suggest a spelling. Value form: string; example: --sponsor 'M.D. Anderson Cancer Center'.
- `--sponsor-role`: Sponsor role.
ClinicalTrials.gov only: lead (default) or any, which adds collaborators; needs --sponsor. Value form: string; example: --sponsor-role any.
- `--sponsor-type`: Funding class.
ClinicalTrials.gov only: registry sponsor funding category; use --sponsor for a sponsor name. Value form: string; example: --sponsor-type other.
- `--status`: Source status.
Exact source status. NCI: Active, Administratively Complete, Approved, Closed to Accrual, Closed to Accrual and Intervention, Complete, INACTIVE, Enrolling by Invitation, Temporarily Closed to Accrual, Temporarily Closed to Accrual and Intervention, Withdrawn. ClinicalTrials.gov uses registry labels. Value form: string; example: --status RECRUITING.
- `--study-type`: Study type.
ClinicalTrials.gov only: exact registry study type. Value form: string; example: --study-type INTERVENTIONAL.
- `--updated-since`: First date.
ClinicalTrials.gov only: first included registry update date. Value form: string; example: --updated-since <updated-since> (syntax; replace the placeholder with your retained value).
- `--updated-until`: Last date.
ClinicalTrials.gov only: last included registry update date. Value form: string; example: --updated-until <updated-until> (syntax; replace the placeholder with your retained value).
- `--variant`: Variant text.
ClinicalTrials.gov only: general text or criteria, with other spellings, and the codon with --gene; no eligibility judgment. Value form: string; example: --variant V600E.
- `--why-stopped`: Stop words.
ClinicalTrials.gov only: keep trials whose registry stop reason contains every word. Each row carries why_stopped. Value form: string; example: --why-stopped enrollment.

## biomcp search variant

```text
Discover source candidates by checked selectors or a gene and protein phrase such as BRAF V600E.

Usage: biomcp search variant [OPTIONS]

Options:
      --build <build>
          MyVariant assembly. Default GRCh38. Required for regions.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --classification <classification>
          ClinVar germline classification property, such as pathogenic or uncertain significance. Requires --source clinvar.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --coding <coding>
          Coding HGVS change searched literally in ClinVar with --gene, without choosing a transcript; --source clinvar is optional.

      --condition <condition>
          Exact MyVariant clinvar.rcv.conditions.name phrase; source text is not a local diagnosis. Requires a declared protein or region selector.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --gene <gene>
          Gene symbol for a change selector or a ClinVar gene listing.

      --has <has>
          Require the selected component's identifier field. Only source-proven mappings are offered.

      --limit <limit>
          Source candidates per page, default 10, maximum 100; all candidates remain candidates.

      --offset <offset>
          Source offset within this command's bounded result window; larger source totals remain visible.

      --protein <protein>
          Explicit substitution or synonymous change using checked amino-acid codes.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --query <query>
          Gene and protein shorthand such as BRAF V600E. With --source myvariant this is raw MyVariant text, passed and echoed unchanged when component policy allows.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --region <region>
          Exact one-based inclusive MyVariant region, such as chr7:55259500-55259600; requires --build.

      --review-status <review_status>
          Published review status phrase. ClinVar uses its source index; MyVariant requires a protein or region selector.

      --source <source>
          Use clinvar with --gene to list VCVs (or with --coding). Use myvariant for raw queries.

```

Search genetic variants by gene, change or region. Sources: clinvar, myvariant.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--build`: MyVariant assembly. Default GRCh38. Required for regions. Value form: string; example: --build GRCh37.
- `--classification`: ClinVar germline classification property, such as pathogenic or uncertain significance. Requires --source clinvar. Value form: string; example: --classification pathogenic.
- `--coding`: Coding HGVS change searched literally in ClinVar with --gene, without choosing a transcript; --source clinvar is optional. Value form: string; example: --coding 'c.3028G>A'.
- `--condition`: Exact MyVariant clinvar.rcv.conditions.name phrase; source text is not a local diagnosis. Requires a declared protein or region selector. Value form: string; example: --condition 'Carcinoma of colon (CRC)'.
- `--gene`: Gene symbol for a change selector or a ClinVar gene listing. Value form: string; example: --gene EGFR.
- `--has`: Require the selected component's identifier field. Only source-proven mappings are offered. Value form: string; example: --has clinvar.
- `--limit`: Source candidates per page, default 10, maximum 100; all candidates remain candidates. Value form: integer; example: --limit 1.
- `--offset`: Source offset within this command's bounded result window; larger source totals remain visible. Value form: integer; example: --offset 1.
- `--protein`: Explicit substitution or synonymous change using checked amino-acid codes. Value form: string; example: --protein L858R.
- `--query`: Gene and protein shorthand such as BRAF V600E. With --source myvariant this is raw MyVariant text, passed and echoed unchanged when component policy allows. Value form: string; example: --query "_id:\"chr10\\:g.121580919del\"".
- `--region`: Exact one-based inclusive MyVariant region, such as chr7:55259500-55259600; requires --build. Value form: string; example: --region chr7:140453136-140453136.
- `--review-status`: Published review status phrase. ClinVar uses its source index; MyVariant requires a protein or region selector. Value form: string; example: --review-status 'no assertion criteria provided'.
- `--source`: Use clinvar with --gene to list VCVs (or with --coding). Use myvariant for raw queries. Value form: string; example: --source myvariant.

## biomcp search grant

```text
Search research projects in NIH RePORTER by topic, investigator, organization and fiscal year. Each row is one award for one fiscal year: a project funded for five years gives five rows, and a multi-part award gives a parent row plus one row per component (`subproject`). An investigator name matches any investigator with each word anywhere in their name; check `investigators[].profile_id` and search again with investigator_id (--investigator-id on the command line).

Usage: biomcp search grant [OPTIONS] [query]

Arguments:
  [query]
          Words that must all appear in the project title, abstract or terms, such as "KRAS G12C".

Options:
      --fiscal-year <fiscal_year>
          One NIH fiscal year, such as 2025; all years by default.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --investigator <investigator>
          Principal investigator name, such as "Pasi Janne". Each word matches any part of any investigator's name, so common names find other people; check the profile IDs.

      --investigator-id <investigator_id>
          RePORTER investigator profile ID from `investigators[].profile_id`, such as 1861387.

      --limit <limit>
          Ten award rows by default, one to 100.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offset <offset>
          Award rows to skip in RePORTER's order; RePORTER pages at most 15,000 deep.

      --organization <organization>
          Funded organization name or part of it, as RePORTER spells it, such as "DANA-FARBER".

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Search NIH RePORTER research grants by topic, investigator, organization and fiscal year. Sources: nih-reporter.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--fiscal-year`: One NIH fiscal year, such as 2025; all years by default. Value form: integer; example: --fiscal-year 2025.
- `--investigator`: Principal investigator name, such as "Pasi Janne". Each word matches any part of any investigator's name, so common names find other people; check the profile IDs. Value form: string; example: --investigator 'Pasi Janne'.
- `--investigator-id`: RePORTER investigator profile ID from `investigators[].profile_id`, such as 1861387. Value form: integer; example: --investigator-id 14892358.
- `--limit`: Ten award rows by default, one to 100. Value form: integer; example: --limit 3.
- `--offset`: Award rows to skip in RePORTER's order; RePORTER pages at most 15,000 deep. Value form: integer; example: --offset 68.
- `--organization`: Funded organization name or part of it, as RePORTER spells it, such as "DANA-FARBER". Value form: string; example: --organization DANA-FARBER.
- `query`: Words that must all appear in the project title, abstract or terms, such as "KRAS G12C".
Form: search grant QUERY; not --query.

## biomcp get

```text
Retrieve one entity and its source sections.

Usage: biomcp get [OPTIONS] <COMMAND>

Commands:
  biomarker      Search NCI by exact NCIt code. Several source rows return candidates without choosing one. The public tier returns codes, name, type, trial count, synonyms, parent_ids, ancestor_ids and eligibility_criterion. No clinical interpretation is performed.
  author         Exact qualified records in caller order, with no name reconciliation.
  cell-line      One exact identity and an optional bounded named section.
  gwas           Source association or study and source context. Reports no personal risk, causal variant or gene, or clinical interpretation of a statistic.
  protein        Read source protein cards; a symbol returns candidates without choosing a protein.
                 Sections disclose source facts with independent row bounds; function keeps all paragraphs.
                 No variant effect, structure, interaction or clinical meaning is inferred. No bioinformatics tool runs.
  phenotype      Read an exact HP term from HPO or Monarch, or page source sections. A term lookup answers terminology; an association answers what its publisher asserts. Neither establishes a diagnosis.
  pathway        Get a human Reactome R-HSA or WikiPathways WP card, summary, genes, Reactome events or bounded all sections. Reactome genes includes database release and pre-page HGNC counts. Membership implies no therapy, response or actionability. No enrichment is calculated.
  study          Exact case-sensitive study card or bounded metadata section. No frequency, denominator, survival or comparison is calculated. Source counts keep their source names.
  pgx            PGx card or section. No phenotype, phase or dose is calculated.
  diagnostic     Get one source record or supported section. A listing is not authorization; a companion row is not a treatment recommendation.
  adverse-event  Exact source report identity and an optional independently paged section.
  disease        Disease details and sections.
  drug           Retrieve one or up to 20 drugs by source ID, brand or generic name, with explicit source-scoped sections.
  gene           Get one to twenty human gene inputs in their original order.
  article        Get one to twenty article inputs in caller order.
  trial          Retrieve exact trial cards in input order; request bounded intact source sections with independent continuations.
  variant        Read an rsID, CAid, clinvar:N, ClinVar accession, reference-qualified HGVS or VCF-style coordinates such as 7-140753336-A-T. RCV and SCV select matching rows in the current ClinVar archive. A versioned VCV requires that exact archive. MyVariant identity lookups default to GRCh38; --build overrides it. Chromosome genomic HGVS requires --build. Use search variant --gene BRAF --protein V600E or search variant --gene PTEN --coding c.333G>T for coding changes. A gene and protein phrase such as BRAF V600E searches for checked allele candidates. With civic alone, use a CIViC profile ID or exact name. Every candidate remains available; source assertions do not classify the variant for the caller.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Retrieve one entity and its source sections.


## biomcp get biomarker

```text
Search NCI by exact NCIt code. Several source rows return candidates without choosing one. The public tier returns codes, name, type, trial count, synonyms, parent_ids, ancestor_ids and eligibility_criterion. No clinical interpretation is performed.

Usage: biomcp get biomarker [OPTIONS] <id>

Arguments:
  <id>
          Exact NCIt code, such as C96022 (CD274 Gene, PD-L1).

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --source <source>
          NCI is the biomarker concept source.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get NCI biomarker concepts by code. Sources: nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

- `id`: Exact NCIt code, such as C96022 (CD274 Gene, PD-L1).
Form: get biomarker ID; not --id.
- `--source`: NCI is the biomarker concept source. Value form: string; example: --source nci.

## biomcp get author

```text
Exact qualified records in caller order, with no name reconciliation.

Usage: biomcp get author [OPTIONS] <ids>...

Arguments:
  <ids>...
          One or more exact qualified IDs.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get research author details. Sources: orcid, semantic-scholar.

- `ids`: One or more exact qualified IDs.
Form: get author IDS...; not --ids.

## biomcp get cell-line

```text
One exact identity and an optional bounded named section.

Usage: biomcp get cell-line [OPTIONS] <id> [section]

Arguments:
  <id>
          One exact primary accession or qualified source ID.

  [section]
          Omit for the default card; all returns default first pages; help get cell-line

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --section-limit <section_limit>
          Row limit (1–100) for one named section; not with all (source variation defaults to 3, others to 5).

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section-offset <section_offset>
          Offset within each independently requested collection.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get cell line details and cross-references. Sources: cellosaurus.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `id`: One exact primary accession or qualified source ID.
Form: get cell-line ID SECTION; not --id.
- `section`: Omit for the default card; all returns default first pages… (full rule with the sections).
Form: get cell-line ID SECTION; not --section.
- `--section-limit`: Row limit (1–100) for one named section; not with all (source variation defaults to 3, others to 5). Value form: integer; example: --section-limit 100.
- `--section-offset`: Offset within each independently requested collection. Value form: integer; example: --section-offset 1.

Omit for the default card; all returns default first pages without --section-limit or --section-offset, and no assay count.

- `names`: Source display names.
- `identity`: Independent species, diseases and qualified warnings.
- `xrefs`: Complete source cross-reference rows.
- `variants`: Complete source variation rows.
- `chembl`: Exact accession-linked ChEMBL cell metadata.
- `all`: Bounded first page of every named section.

## biomcp get gwas

```text
Source association or study and source context. Reports no personal risk, causal variant or gene, or clinical interpretation of a statistic.

Usage: biomcp get gwas [OPTIONS] <id> [section]

Arguments:
  <id>
          Qualified association ID or exact GCST study accession.

  [section]
          Association loci or study associations and ancestries; help get gwas

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --section-limit <section_limit>
          Maximum source relation rows.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section-offset <section_offset>
          Source relation row offset.

      --snapshot <snapshot>
          Retained ancestry reply for a local page.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get GWAS Catalog associations or studies. Sources: gwas.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `id`: Qualified association ID or exact GCST study accession.
Form: get gwas ID SECTION; not --id.
- `section`: Association loci or study associations and ancestries… (full rule with the sections).
Form: get gwas ID SECTION; not --section.
- `--section-limit`: Maximum source relation rows. Value form: integer; example: --section-limit 1.
- `--section-offset`: Source relation row offset. Value form: integer; example: --section-offset 0.
- `--snapshot`: Retained ancestry reply for a local page. Value form: string; example: --snapshot <snapshot> (syntax; replace the placeholder with your retained value).

Association loci or study associations and ancestries.

- `loci`: Source association loci.
- `associations`: Source study association pages.
- `ancestries`: Source study ancestry rows.

## biomcp get protein

```text
Read source protein cards; a symbol returns candidates without choosing a protein.
Sections disclose source facts with independent row bounds; function keeps all paragraphs.
No variant effect, structure, interaction or clinical meaning is inferred. No bioinformatics tool runs.

Usage: biomcp get protein [OPTIONS] <input>...

Arguments:
  <input>...
          Accessions or gene symbols in order. Spaces or commas.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --section <section>
          Select source sections or all bounded first pages; function; help get protein

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section-limit <section_limit>
          First-page row limit; function keeps one whole source text record and does not page its paragraphs.

      --section-offset <section_offset>
          Zero-based row offset when paging one protein's `chembl` mechanisms.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get protein details and source annotations. Sources: chembl, complex-portal, hgnc, interpro, string-db, uniprot.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `input`: Accessions or gene symbols in order. Spaces or commas.
Form: get protein INPUT...; not --input.
- `--section`: Select source sections or all bounded first pages; function… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section function.
- `--section-limit`: First-page row limit; function keeps one whole source text record and does not page its paragraphs. Value form: integer; example: --section-limit 2.
- `--section-offset`: Zero-based row offset when paging one protein's `chembl` mechanisms. Value form: integer; example: --section-offset 2.

Select source sections or all bounded first pages; function keeps one whole text record.

- `features`: Source UniProt features.
- `domains`: Source InterPro entry matches.
- `isoforms`: Source alternative products.
- `complexes`: Exact human Complex Portal complex headers.
- `interactions`: STRING partners with combined scores of 0.4 or higher.
- `chembl`: ChEMBL human single-protein target with assay and activity totals and curated drug mechanisms.
- `structures`: Source structure cross-reference links.
- `function`: One whole source function text record with all source paragraphs.
- `diseases`: UniProt disease notes, including free-text comments without a disease accession.
- `sequence`: Direct exact-identity sequence and audit metadata.
- `all`: Bounded first page of every named section.

## biomcp get phenotype

```text
Read an exact HP term from HPO or Monarch, or page source sections. A term lookup answers terminology; an association answers what its publisher asserts. Neither establishes a diagnosis.

Usage: biomcp get phenotype [OPTIONS] <id> [section]

Arguments:
  <id>
          Exact HP identifier.

  [section]
          Absent means the source identity card; help get phenotype

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --section-limit <section_limit>
          Default five text/link rows, one complete association row or 50 ancestors.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section-offset <section_offset>
          Source section row offset.

      --snapshot <snapshot>
          Retained exact source reply for local text and link pages; unsupported for diseases, genes and ancestors.

      --source <source>
          HPO or Monarch for cards, synonyms and xrefs; Monarch only for hierarchy, diseases and genes; OLS only for ancestors. Defaults to HPO for cards, synonyms and xrefs, OLS for ancestors, otherwise Monarch.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get human phenotype details and relationships. Sources: hpo, monarch, ols.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `id`: Exact HP identifier.
Form: get phenotype ID SECTION; not --id.
- `section`: Absent means the source identity card… (full rule with the sections).
Form: get phenotype ID SECTION; not --section.
- `--section-limit`: Default five text/link rows, one complete association row or 50 ancestors. Value form: integer; example: --section-limit 1.
- `--section-offset`: Source section row offset. Value form: integer; example: --section-offset 0.
- `--snapshot`: Retained exact source reply for local text and link pages; unsupported for diseases, genes and ancestors. Value form: string; example: --snapshot <snapshot> (syntax; replace the placeholder with your retained value).
- `--source`: HPO or Monarch for cards, synonyms and xrefs; Monarch only for hierarchy, diseases and genes; OLS only for ancestors. Defaults to HPO for cards, synonyms and xrefs, OLS for ancestors, otherwise Monarch. Value form: string; example: --source monarch.

Absent means the source identity card.

- `synonyms`: Source synonyms.
- `xrefs`: Source cross references.
- `hierarchy`: Source direct parent and child links.
- `diseases`: Direct disease links.
- `genes`: Direct human gene links.
- `ancestors`: Every ancestor term up to the ontology root, from OLS.

## biomcp get pathway

```text
Get a human Reactome R-HSA or WikiPathways WP card, summary, genes, Reactome events or bounded all sections. Reactome genes includes database release and pre-page HGNC counts. Membership implies no therapy, response or actionability. No enrichment is calculated.

Usage: biomcp get pathway [OPTIONS] <id> [section]

Arguments:
  <id>
          Exact human Reactome or WikiPathways identity without version suffixes. Events need an R-HSA ID.

  [section]
          Omit for the card; WikiPathways has summary and genes; help get pathway

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --fresh[=<fresh>]
          Request a new source observation.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --gene-products[=<gene_products>]
          With the genes or all section: keep only gene-product references, as `pathway genes --gene-products` does.

          [default: false]
          [possible values: true, false]

      --pool <pool>
          Retained snapshot, when continuing a source relation.

      --section-limit <section_limit>
          Bounded initial section size; each all section has its own first page.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --section-offset <section_offset>
          Source relation offset for a selected genes or events section.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

```

Get human pathway details. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--fresh`: Request a new source observation. Value form: boolean; example: --fresh.
- `--gene-products`: With the genes or all section: keep only gene-product references, as `pathway genes --gene-products` does. Value form: boolean; example: --gene-products.
- `id`: Exact human Reactome or WikiPathways identity without version suffixes. Events need an R-HSA ID.
Form: get pathway ID SECTION; not --id.
- `--pool`: Retained snapshot, when continuing a source relation. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `section`: Omit for the card; WikiPathways has summary and genes… (full rule with the sections).
Form: get pathway ID SECTION; not --section.
- `--section-limit`: Bounded initial section size; each all section has its own first page. Value form: integer; example: --section-limit 2.
- `--section-offset`: Source relation offset for a selected genes or events section. Value form: integer; example: --section-offset 0.

Omit for the card; WikiPathways has summary and genes sections.

- `summary`: Complete source description.
- `genes`: Namespaced source participants with exact resolved gene joins.
- `events`: Source Reactome event objects and unresolved database references.
- `all`: Each source-supported section's bounded first page.

## biomcp get study

```text
Exact case-sensitive study card or bounded metadata section. No frequency, denominator, survival or comparison is calculated. Source counts keep their source names.

Usage: biomcp get study [OPTIONS] <id> [section]

Arguments:
  <id>
          Exact study ID.

  [section]
          Omit for the study card; help get study

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --gene <gene>
          HUGO symbol or Entrez ID. Required for mutations, structural-variants and cna.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --molecular-profile <molecular_profile>
          Exact profile ID. Defaults to the first of that section's kind.

      --section-limit <section_limit>
          Rows per section (default 5).

      --section-offset <section_offset>
          Offset in one section.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get cancer genomics study details. Sources: cbioportal.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--gene`: HUGO symbol or Entrez ID. Required for mutations, structural-variants and cna. Value form: string; example: --gene ERBB2.
- `id`: Exact study ID.
Form: get study ID SECTION; not --id.
- `--molecular-profile`: Exact profile ID. Defaults to the first of that section's kind. Value form: string; example: --molecular-profile skcm_tcga_pan_can_atlas_2018_mutations.
- `section`: Omit for the study card… (full rule with the sections).
Form: get study ID SECTION; not --section.
- `--section-limit`: Rows per section (default 5). Value form: integer; example: --section-limit 2.
- `--section-offset`: Offset in one section. Value form: integer; example: --section-offset 45.

Omit for the study card.

- `profiles`: Molecular profiles.
- `sample-lists`: Sample-list metadata.
- `mutations`: Mutation rows for one gene, using the all-cases sample list.
- `structural-variants`: Fusions and rearrangements for one gene.
- `samples`: Sample IDs and types.
- `cna`: Discrete copy-number counts for one gene.
- `files`: Repository file links.
- `all`: First pages; mutations require a gene.

## biomcp get pgx

```text
PGx card or section. No phenotype, phase or dose is calculated.

Usage: biomcp get pgx [OPTIONS] --source <source> [section]

Arguments:
  [section]
          One named section; omitted means the CPIC gene card; help get pgx

Options:
      --annotation-id <annotation_id>
          Checked ClinPGx accession, never a shared PaId.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --diplotype <diplotype>
          Unchanged declared expression required for the diplotype section only.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --drug <drug>
          Drug name for ClinPGx clinical annotations.

      --drug-id <drug_id>
          Exact published CPIC drug key; recommendations only.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --gene <gene>
          Explicit source gene symbol.

      --kind <kind>
          One ClinPGx collection; clinical is the default only on annotations.

      --level <level>
          Evidence level for ClinPGx clinical annotations.

      --phenotype <phenotype>
          Exact CPIC phenotype for the gene, such as Poor Metabolizer; recommendations with --drug-id only.

      --section-limit <section_limit>
          Rows per page: three clinical, five elsewhere.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --section-offset <section_offset>
          Offset within the selected section.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --snapshot <snapshot>
          Retained collection for local continuation.

      --source <source>
          Required source, checked against the section.

```

Get pharmacogenomic evidence and source sections. Sources: clinpgx, cpic.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--annotation-id`: Checked ClinPGx accession, never a shared PaId. Value form: string; example: <annotation-id> (syntax; replace the placeholder with your retained value); only with --source clinpgx.
- `--diplotype`: Unchanged declared expression required for the diplotype section only. Value form: string; example: 'c.1905+1G>A (*2A)/Reference'; only with --source cpic.
- `--drug`: Drug name for ClinPGx clinical annotations. Value form: string; example: warfarin; only with --source clinpgx.
- `--drug-id`: Exact published CPIC drug key; recommendations only. Value form: string; example: RxNorm:343047; only with --source cpic.
- `--gene`: Explicit source gene symbol. Value form: string; example: DPYD.
- `--kind`: One ClinPGx collection; clinical is the default only on annotations. Value form: string; example: clinical; only with --source clinpgx.
- `--level`: Evidence level for ClinPGx clinical annotations. Value form: string; example: 1A; only with --source clinpgx.
- `--phenotype`: Exact CPIC phenotype for the gene, such as Poor Metabolizer; recommendations with --drug-id only. Value form: string; example: 'Poor Metabolizer'; only with --source cpic.
- `section`: One named section; omitted means the CPIC gene card… (full rule with the sections).
Form: get pgx SECTION; not --section.
- `--section-limit`: Rows per page: three clinical, five elsewhere. Value form: integer; example: 1.
- `--section-offset`: Offset within the selected section. Value form: integer; example: 0.
- `--snapshot`: Retained collection for local continuation. Value form: string; example: <snapshot> (syntax; replace the placeholder with your retained value); only with --source clinpgx.
- `--source`: Required source, checked against the section. Value form: string; example: cpic.

One named section; omitted means the CPIC gene card.

- `recommendations`: Complete source recommendation contexts.
- `guidelines`: Source guideline references.
- `diplotype`: Declared source diplotype lookup.
- `annotations`: One ClinPGx annotation kind.

## biomcp get diagnostic

```text
Get one source record or supported section. A listing is not authorization; a companion row is not a treatment recommendation.

Usage: biomcp get diagnostic [OPTIONS] --source <source> <id> [section]

Arguments:
  <id>
          Source identity. Omit the GTR version to look up the current version.

  [section]
          GTR: genes, conditions, methods. PMA: regulatory,; help get diagnostic

Options:
      --bundle-revision <bundle_revision>
          Immutable stored bundle revision retained by a continuation.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --find <find>
          PMA summary: case-insensitive exact text to find; section offset then counts passages.

      --section-limit <section_limit>
          Maximum source rows; omitted means five rows, or one regulatory fragment.

      --section-offset <section_offset>
          Zero-based source row or fragment offset.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --source <source>
          Explicit source: GTR accession with optional version, WHO Product ID, PMA P number,
          510(k) K or De Novo DEN number or device recall Z-NNNN-YYYY or Z-NNNN-YY.

      --supplement <supplement>
          Exact source PMA supplement; absent selects the base row.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get diagnostic test or device details. Sources: fda-510k, fda-device-recall, fda-pma, gtr, who-ivd.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--bundle-revision`: Immutable stored bundle revision retained by a continuation. Value form: string; example: --bundle-revision <bundle-revision> (syntax; replace the placeholder with your retained value).
- `--find`: PMA summary: case-insensitive exact text to find; section offset then counts passages. Value form: string; example: --find 'PBLAC score of ≥ 150 for 3 months prior to study enrollment; OR PBLAC score ≥ 150 for one month'.
- `id`: Source identity. Omit the GTR version to look up the current version.
Form: get diagnostic ID SECTION; not --id.
- `section`: GTR: genes, conditions, methods. PMA: regulatory,… (full rule with the sections).
Form: get diagnostic ID SECTION; not --section.
- `--section-limit`: Maximum source rows; omitted means five rows, or one regulatory fragment. Value form: integer; example: --section-limit 2.
- `--section-offset`: Zero-based source row or fragment offset. Value form: integer; example: --section-offset 9.
- `--source`: Explicit source: GTR accession with optional version, WHO Product ID, PMA P number,
510(k) K or De Novo DEN number or device recall Z-NNNN-YYYY or Z-NNNN-YY. Value form: string; example: --source gtr.
- `--supplement`: Exact source PMA supplement; absent selects the base row. Value form: string; example: --supplement S020.

GTR: genes, conditions, methods. PMA: regulatory, supplements, summary.
WHO, 510(k) and device recalls have no sections; omit for the card.

- `genes`: GTR source gene rows; five per page.
- `conditions`: GTR source condition rows; five per page.
- `methods`: GTR source method entries; five per page.
- `summary`: FDA SSED PDF text: 25 MiB, 100 pages and 6144 escaped bytes per fragment; scans without text are explicit.
- `regulatory`: Selected PMA submission statement; one fragment per page.
- `supplements`: PMA base application supplement headers; five per page.

## biomcp get adverse-event

```text
Exact source report identity and an optional independently paged section.

Usage: biomcp get adverse-event [OPTIONS] <id> [section]

Arguments:
  <id>
          Published report ID with no source prefix.

  [section]
          FAERS owns drugs, reactions and identifiers; MAUDE owns; help get adverse-event

Options:
      --drug-index <drug_index>
          Absolute source-array index; required only for identifier sections.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section-limit <section_limit>
          Whole source rows per section page.

      --section-offset <section_offset>
          Offset within the selected source section.

      --snapshot <snapshot>
          Checked retained report snapshot for source-free continuation.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --source <source>
          FAERS by default; MAUDE is explicit.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get a drug, device or vaccine adverse event report. Sources: faers, maude.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--drug-index`: Absolute source-array index; required only for identifier sections. Value form: integer; example: --drug-index 0.
- `id`: Published report ID with no source prefix.
Form: get adverse-event ID SECTION; not --id.
- `section`: FAERS owns drugs, reactions and identifiers; MAUDE owns… (full rule with the sections).
Form: get adverse-event ID SECTION; not --section.
- `--section-limit`: Whole source rows per section page. Value form: integer; example: --section-limit 1.
- `--section-offset`: Offset within the selected source section. Value form: integer; example: --section-offset 0.
- `--snapshot`: Checked retained report snapshot for source-free continuation. Value form: string; example: --snapshot <snapshot> (syntax; replace the placeholder with your retained value).
- `--source`: FAERS by default; MAUDE is explicit. Value form: string; example: --source maude.

FAERS owns drugs, reactions and identifiers; MAUDE owns devices and narrative. openFDA's public FAERS data carries no case narrative; the FAERS card's case_event_date holds the case event date. Omitted means card only.

- `drugs`: Independent source drug rows.
- `reactions`: Independent source reaction rows.
- `unii`: Source UNII strings.
- `rxcui`: Source RxCUI strings.
- `product-ndc`: Source product NDC strings.
- `package-ndc`: Source package NDC strings.
- `spl-id`: Source SPL IDs.
- `spl-set-id`: Source SPL set IDs.
- `application-number`: Source application numbers.
- `devices`: Source device rows.
- `narrative`: Complete source MAUDE narrative rows; openFDA's public FAERS data carries no case narrative.

## biomcp get disease

```text
Disease details and sections.

Usage: biomcp get disease [OPTIONS] <id> [section]

Arguments:
  <id>
          Disease CURIE, SEER site code or name, or exact curation name.

  [section]
          Omit for the card; help get disease

Options:
      --age-range <age_range>
          Source age-range code.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --classification <classification>
          Exact gene validity classification.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --dataset <dataset>
          Requested dataset code.

      --interval <interval>
          Survival interval code.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --ontology <ontology>
          OLS ontology. Defaults to the ID’s ontology or MONDO.

      --period <period>
          Incidence period code.

      --race <race>
          Source race code.

      --section-limit <section_limit>
          Rows per page. Default 5, Monarch genes 2, phenotypes 1.

      --section-offset <section_offset>
          Row offset.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --sex <sex>
          Source sex code.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --source <source>
          Default MyDisease. Gene validity uses both.

      --source-title-prefix[=<source_title_prefix>]
          Match publisher titles starting with ID text. Gene validity only.

          [default: false]
          [possible values: true, false]

      --submitter <submitter>
          Exact GenCC submitter or ClinGen panel.

```

Get disease details and source statistics. Sources: clingen, gencc, monarch, mydisease, ols, orphadata, seer.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--age-range`: Source age-range code. Value form: string; try 1.
- `--classification`: Exact gene validity classification. Value form: string; try refuted.
- `--dataset`: Requested dataset code. Value form: string; try 4.
- `id`: Disease CURIE, SEER site code or name, or exact curation name.
Form: get disease ID SECTION; not --id.
- `--interval`: Survival interval code. Value form: string; try 5.
- `--ontology`: OLS ontology. Defaults to the ID’s ontology or MONDO. Value form: string; try mondo.
- `--period`: Incidence period code. Value form: string; try --period 5.
- `--race`: Source race code. Value form: string; try --race 1.
- `section`: Omit for the card… (full rule with the sections).
Form: get disease ID SECTION; not --section.
- `--section-limit`: Rows per page. Default 5, Monarch genes 2, phenotypes 1. Value form: integer; try --section-limit 1.
- `--section-offset`: Row offset. Value form: integer; try --section-offset 1.
- `--sex`: Source sex code. Value form: string; try 3.
- `--source`: Default MyDisease. Gene validity uses both. Value form: string; try seer.
- `--source-title-prefix`: Match publisher titles starting with ID text. Gene validity only. Value form: boolean.
- `--submitter`: Exact GenCC submitter or ClinGen panel. Value form: string; try 'Other Expert Panel'.

Omit for the card.

- `synonyms`: Publisher synonyms.
- `xrefs`: Source cross-references. Use --source ols for publisher-supplied target URLs.
- `hierarchy`: Parent terms.
- `genes`: Includes descendant diseases.
- `phenotypes`: Includes descendants and negated rows.
- `incidence`: Incidence by stage.
- `survival`: Annual survival.
- `prevalence`: Orphanet prevalence, onset and inheritance.
- `gene-validity`: ClinGen and GenCC curations. Filters ignore case.

## biomcp get drug

```text
Retrieve one or up to 20 drugs by source ID, brand or generic name, with explicit source-scoped sections.

Usage: biomcp get drug [OPTIONS] <input>...

Arguments:
  <input>...
          1–20 IDs or brand/generic names. Spaces or commas; fda-dsc requires the communication UUID. Keep spaces in WHO references. Exact brands first. Drugs@FDA: NDA/BLA before ANDA, then first approval. EMA: first authorisation. Labels: own name, FDA reference, packager, newest; several products partial; or an application number. Others: search order. Replies list up to 5 alternatives and the total. UUIDs: search drug NAME --source fda-dsc. Salt forms are matched to their parent. A brand spelled as its ingredient is generic. USAN: https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines

Options:
      --civic-cursor <civic_cursor>
          CIViC cursor. Continue this drug, profile and collection. Only with --source civic.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --civic-kind <civic_kind>
          CIViC collection. Evidence or assertions in this profile. Only with --source civic.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --civic-profile <civic_profile>
          CIViC profile. Selects a molecular profile for this drug. Only with --source civic.

      --decision-from <decision_from>
          From YYYY[-MM[-DD]]. Inclusive. Approvals or label-history.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --decision-to <decision_to>
          To YYYY[-MM[-DD]]. Inclusive. Approvals or label-history.

      --document-id <document_id>
          FDA Letter PDF ID only (not Label PDFs). Use label-history for Label PDFs. Limits: 25 MiB, 100 pages and 6144 escaped bytes per fragment. Reports scans without text.
          Only with --source drugsfda. Only with section approvals.

      --every-version[=<every_version>]
          All label-history versions; omit for binary-halving.

          [default: false]
          [possible values: true, false]

      --evidence-level <evidence_level>...
          A–E
          Source CIViC evidence levels; repeat to include several levels.
          Only with --source civic on get drug, and the civic section on get variant.

      --evidence-significance <evidence_significance>
          Significance
          Source CIViC evidence significance, such as resistance or sensitivityresponse.
          Only with --source civic on get drug, and the civic section on get variant.

      --evidence-status <evidence_status>
          Status
          Defaults to accepted and submitted. Also filters assertions.
          Only with --source civic on get drug, and the civic section on get variant.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --find <find>...
          Exact label text. Repeat for OR. Ignore case and whitespace breaks. History also ignores hyphenation.
          Label: search all fields if no section. Two excerpts per section, up to five named sections and five SPL sets.
          Only with section label or label-history.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --label-section <label_section>
          Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers).
          Comma-separated. Omit to list fields.
          Current subsections take :NUMBER or :TITLE, e.g. dosage_and_administration:2.1.
          warnings_and_precautions reads warnings_and_cautions.
          For Drugs@FDA history: boxed_warning, indications_and_usage, dosage_forms_and_strengths,
          contraindications, warnings_and_cautions, adverse_reactions, drug_interactions or
          use_in_specific_populations (comma-separated).
          Only with section label or label-history.

      --partner <partner>
          Interaction partner. Keep pairs matching a DDInter ID or full name (any case). Retry missing names with aliases.
          Only with section interactions.

      --product-number <product_number>
          Application product number. Only with --source drugsfda. Only with section approvals.

      --section <section>
          Source sections; help get drug

      --section-limit <section_limit>
          Page size. Max 200: approvals, interactions, label, regulatory, xrefs, essential-medicines, CIViC claims (or mixed).
          Else 1–50; label-history opens at most 10 PDFs.

      --section-offset <section_offset>
          Zero-based offset. History search needs --every-version or --limit.

      --source <source>
          Omit to infer from section. Identity and mixed sections default to MyChem.

```

Get drug or medicine. Sources: chembl, civic, ddinter, drugsfda, ema, fda-drug-recall, fda-dsc, mychem, openfda-label, opentargets, who-eml, who-pq.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--civic-cursor`: CIViC cursor. Continue this drug, profile and collection. Only with --source civic. Value form: string; example: --civic-cursor <cursor from next>.
- `--civic-kind`: CIViC collection. Evidence or assertions in this profile. Only with --source civic. Value form: string; example: --civic-kind assertions.
- `--civic-profile`: CIViC profile. Selects a molecular profile for this drug. Only with --source civic. Value form: integer; example: --civic-profile 5117.
- `--decision-from`: From YYYY[-MM[-DD]]. Inclusive. Approvals or label-history. Value form: string; example: --decision-from 2020-08-01; only with --source drugsfda.
- `--decision-to`: To YYYY[-MM[-DD]]. Inclusive. Approvals or label-history. Value form: string; example: --decision-to 2020-08-31; only with --source drugsfda.
- `--document-id`: FDA Letter PDF ID only (not Label PDFs). Use label-history for Label PDFs. Limits: 25 MiB, 100 pages and 6144 escaped bytes per fragment. Reports scans without text.
Only with --source drugsfda. Only with section approvals. Value form: string; example: --document-id 64255.
- `--every-version`: All label-history versions; omit for binary-halving. Value form: boolean; example: --every-version.
- `--evidence-level`: A–E
Source CIViC evidence levels; repeat to include several levels.
Only with --source civic on get drug, and the civic section on get variant. Value form: repeatable values (repeat the flag); example: --evidence-level A.
- `--evidence-significance`: Significance
Source CIViC evidence significance, such as resistance or sensitivityresponse.
Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-significance resistance.
- `--evidence-status`: Status
Defaults to accepted and submitted. Also filters assertions.
Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-status submitted.
- `--find`: Exact label text. Repeat for OR. Ignore case and whitespace breaks. History also ignores hyphenation.
Label: search all fields if no section. Two excerpts per section, up to five named sections and five SPL sets.
Only with section label or label-history. Value form: repeatable values (repeat the flag); example: --find vasculitis.
- `input`: 1–20 IDs or brand/generic names. Spaces or commas; fda-dsc requires the communication UUID. Keep spaces in WHO references. Exact brands first. Drugs@FDA: NDA/BLA before ANDA, then first approval. EMA: first authorisation. Labels: own name, FDA reference, packager, newest; several products partial; or an application number. Others: search order. Replies list up to 5 alternatives and the total. UUIDs: search drug NAME --source fda-dsc. Salt forms are matched to their parent. A brand spelled as its ingredient is generic. USAN: https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines
Form: get drug INPUT...; not --input.
- `--label-section`: Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers).
Comma-separated. Omit to list fields.
Current subsections take :NUMBER or :TITLE, e.g. dosage_and_administration:2.1.
warnings_and_precautions reads warnings_and_cautions.
For Drugs@FDA history: boxed_warning, indications_and_usage, dosage_forms_and_strengths,
contraindications, warnings_and_cautions, adverse_reactions, drug_interactions or
use_in_specific_populations (comma-separated).
Only with section label or label-history. Value form: string; example: --label-section warnings_and_cautions.
- `--partner`: Interaction partner. Keep pairs matching a DDInter ID or full name (any case). Retry missing names with aliases.
Only with section interactions. Value form: string; example: --partner DDInter9005; only with --source ddinter.
- `--product-number`: Application product number. Only with --source drugsfda. Only with section approvals. Value form: string; example: --product-number 001.
- `--section`: Source sections. Value form: repeatable values (repeat the flag); example: --section xrefs.
- `--section-limit`: Page size. Max 200: approvals, interactions, label, regulatory, xrefs, essential-medicines, CIViC claims (or mixed).
Else 1–50; label-history opens at most 10 PDFs. Value form: integer; example: --section-limit 2.
- `--section-offset`: Zero-based offset. History search needs --every-version or --limit. Value form: integer; example: --section-offset 35.
- `--source`: Omit to infer from section. Identity and mixed sections default to MyChem. Value form: string; example: --source ema.

Sections; omit for card; label-history lists versions or searches with --find.

- `xrefs`: Paged identity cross-references and product links. MyChem includes ChEMBL ATC codes.
- `targets`: Source target and mechanism relations.
- `indications`: Source indication wording.
- `civic`: Source CIViC therapy evidence and profile context.
- `label`: Exact label heading, application numbers and recent major changes.
- `approvals`: Source application and product history rows.
- `label-history`: Drugs@FDA and DailyMed label versions newest first; add --find to search label PDFs.
- `regulatory`: Source-scoped regulator events.
- `interactions`: DDInter partners and levels (default five per page). `levels` counts pairs across all pages. For management and mechanism text, follow `next` to the openFDA drug_interactions label field.
- `markets`: One row per market (Drugs@FDA, EMA, WHO prequalification). Use --source for one market.
- `essential-medicines`: eEML listings: core or complementary, section, indication, date added, therapeutic alternatives and Expert Committee text (default five per page).

## biomcp get gene

```text
Get one to twenty human gene inputs in their original order.

Usage: biomcp get gene [OPTIONS] <input>...

Arguments:
  <input>...
          Gene symbols or IDs in order. Use spaces or commas.

Options:
      --constraint-release <constraint_release>
          Choose a gnomAD release for MANE Select.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --section <section>
          Requested section words, preserving caller order and repetitions; help get gene

      --section-only[=<section_only>]
          Keep resolved identity and constraint rows. Use with the constraint section.

          [default: false]
          [possible values: true, false]

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get gene identities and source annotations. Sources: civic, clingen, clinvar, gencc, gnomad, hgnc, hpa, mygene, oncokb, reactome, uniprot.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

- `input`: Gene symbols or IDs in order. Use spaces or commas.
Form: get gene INPUT...; not --input.
- `--constraint-release`: Choose a gnomAD release for MANE Select. Value form: string; example: --constraint-release v4.1.
- `--section`: Requested section words, preserving caller order and repetitions… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section clingen.
- `--section-only`: Keep resolved identity and constraint rows. Use with the constraint section. Value form: boolean; example: --section-only.

Requested section words, preserving caller order and repetitions.
Trailing section words select sections. Use --section WORD to keep inputs that equal a section word as inputs.
A later word near a section name, or naming another record's section, is refused; give such an ID first or use --section.

- `protein`: Reviewed human proteins.
- `civic`: CIViC gene curation.
- `clingen`: ClinGen validity and dosage.
- `gencc`: GenCC submitter assessments.
- `clinvar`: ClinVar germline classification counts.
- `constraint`: Population constraint metrics.
- `expression`: Human Protein Atlas expression.
- `pathways`: Human Reactome pathways.
- `oncokb`: Keyed OncoKB annotations.
- `all`: Every landed section.

## biomcp get article

```text
Get one to twenty article inputs in caller order.

Usage: biomcp get article [OPTIONS] <input>...

Arguments:
  <input>...
          PubMed, PMC, DOI or Europe PMC preprint IDs in order. Use spaces or commas.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --section <section>
          Requested section words; trailing words and --section share; help get article

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get research article details. Sources: europepmc, icite, pmc-oa, pubmed, pubtator, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

- `input`: PubMed, PMC, DOI or Europe PMC preprint IDs in order. Use spaces or commas.
Form: get article INPUT...; not --input.
- `--section`: Requested section words; trailing words and --section share… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section fulltext.

Requested section words; trailing words and --section share this field.

- `annotations`: Normalized text-mined entities from PubTator3.
- `fulltext`: Licensed PMC body outline; license_terms says what the license allows.
- `supplements`: Supplementary files confirmed by PMC metadata.
- `tldr`: Machine-written Semantic Scholar summary and counts.
- `citations`: Citation counts from NIH iCite.
- `indexing`: MeSH, keywords and author indexing from the citation.
- `pdf`: Publisher PDF link and license terms, without downloading.
- `all`: Every landed article section.

## biomcp get trial

```text
Retrieve exact trial cards in input order; request bounded intact source sections with independent continuations.

Usage: biomcp get trial [OPTIONS] <input>...

Arguments:
  <input>...
          1–20 NCT IDs. Space or comma.

Options:
      --distance <distance>
          Positive radius in mi or km. Needs --lat and --lon.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --find <find>
          Match a title, event term or organ system in posted results, ignoring case.

      --lat <lat>
          Latitude in degrees. With --lon, sort locations by straight-line miles and default to that section.

      --limit <limit>
          Up to 200 records per page. Sections other than locations also have byte limits.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --lon <lon>
          Longitude in degrees.

      --offset <offset>
          Skip characters in eligibility or NCI summary, records elsewhere.

      --pool <pool>
          Stored record from a continuation.

      --record-type <record_type>
          Keep this record type in posted results before paging.

      --section <section>
          Optional intact source sections. Default cards only; diseases; help get trial

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --source <source>
          Defaults to ClinicalTrials.gov. No fallback.

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --state <state>
          Registry state label, ignoring ASCII case.

      --status <status>
          Site status, such as RECRUITING.

```

Get clinical trial details. Sources: ctgov, nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--distance`: Positive radius in mi or km. Needs --lat and --lon. Value form: string; example: --distance 50km.
- `--find`: Match a title, event term or organ system in posted results, ignoring case. Value form: string; example: --find cardiac.
- `input`: 1–20 NCT IDs. Space or comma.
Form: get trial INPUT...; not --input.
- `--lat`: Latitude in degrees. With --lon, sort locations by straight-line miles and default to that section. Value form: string; example: --lat 39.96.
- `--limit`: Up to 200 records per page. Sections other than locations also have byte limits. Value form: integer; example: --limit 1.
- `--lon`: Longitude in degrees. Value form: string; example: --lon -83.00.
- `--offset`: Skip characters in eligibility or NCI summary, records elsewhere. Value form: integer; example: --offset 0.
- `--pool`: Stored record from a continuation. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--record-type`: Keep this record type in posted results before paging. Value form: string; example: --record-type serious-event.
- `--section`: Optional intact source sections. Default cards only; diseases… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section outcomes.
- `--source`: Defaults to ClinicalTrials.gov. No fallback. Value form: string; example: --source nci.
- `--state`: Registry state label, ignoring ASCII case. Value form: string; example: --state ohio.
- `--status`: Site status, such as RECRUITING. Value form: string; example: --status RECRUITING.

Optional intact source sections. Default cards only; diseases and summary require NCI. NCI locations, contacts, references and documents are unsupported.

- `eligibility`: Criteria and age/sex fields.
- `outcomes`: Primary, secondary and other outcomes.
- `results`: Posted outcomes and analyses, then flow, baseline and adverse events (ClinicalTrials.gov).
- `flow`: Started, completed, and not completed by arm and period, with reasons (ClinicalTrials.gov).
- `baseline`: Baseline populations, groups and measures (ClinicalTrials.gov).
- `arms`: Arms and linked interventions.
- `locations`: ClinicalTrials.gov sites with contacts. Count missing coordinates before radius filtering.
- `contacts`: Central contacts and officials with roles.
- `references`: Publication IDs and reference types.
- `documents`: Document metadata and URLs.
- `all`: All sections page separately. Flow and baseline stay in results.
- `diseases`: NCI disease concepts and enrichment.
- `summary`: NCI summary, paged by character.

## biomcp get variant

```text
Read an rsID, CAid, clinvar:N, ClinVar accession, reference-qualified HGVS or VCF-style coordinates such as 7-140753336-A-T. RCV and SCV select matching rows in the current ClinVar archive. A versioned VCV requires that exact archive. MyVariant identity lookups default to GRCh38; --build overrides it. Chromosome genomic HGVS requires --build. Use search variant --gene BRAF --protein V600E or search variant --gene PTEN --coding c.333G>T for coding changes. A gene and protein phrase such as BRAF V600E searches for checked allele candidates. With civic alone, use a CIViC profile ID or exact name. Every candidate remains available; source assertions do not classify the variant for the caller.

Usage: biomcp get variant [OPTIONS] <input> [section]...

Arguments:
  <input>
          Variant ID, RCV/SCV, or gene and protein. With civic alone, use a CIViC profile ID or exact name.

  [section]...
          Sections; help get variant

Options:
      --build <build>
          Assembly
          MyVariant identity assembly defaults to GRCh38; chromosome genomic HGVS requires an explicit build.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --civic-cursor <civic_cursor>
          Cursor
          Source CIViC cursor, retained unchanged. Only with section civic or all.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --civic-kind <civic_kind>
          Claims
          Source CIViC claim collection within the selected profile. Only with section civic or all.

      --civic-profile <civic_profile>
          Selected CIViC molecular profile for source claim paging. Only with section civic or all.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --clinvar-kind <clinvar_kind>
          Kind
          ClinVar record kind: vcv, rcv or scv (one row per submission per classification area); the section total counts only that kind. Only with section clinvar or all.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --disease <disease>
          Disease
          CIViC disease name text; CIViC matches it natively against evidence and assertion diseases. Only with section civic or all.

      --drug <drug>
          Drug
          CIViC therapy name text; CIViC matches it natively against evidence and assertion therapies. Only with section civic or all.

      --evidence-level <evidence_level>...
          A–E
          Source CIViC evidence levels; repeat to include several levels.
          Only with --source civic on get drug, and the civic section on get variant.

      --evidence-significance <evidence_significance>
          Significance
          Source CIViC evidence significance, such as resistance or sensitivityresponse.
          Only with --source civic on get drug, and the civic section on get variant.

      --evidence-status <evidence_status>
          Status
          Defaults to accepted and submitted. Also filters assertions.
          Only with --source civic on get drug, and the civic section on get variant.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

      --limit <limit>
          Candidate rows per page.

      --offset <offset>
          Candidate rows to skip in source order.

      --resolver <resolver>
          Resolver.
          Resolver for reference-qualified notation; never repairs the input locally.

      --section-limit <section_limit>
          Rows per named source section page; omitted uses the source default.

      --section-offset <section_offset>
          Source rows to skip independently of identity candidate paging.

      --tumor-type <tumor_type>
          Tumor
          Explicit tumor context for keyed OncoKB annotation.

      --candidate-limit <candidate_limit>
          The candidates' --limit when a section is named.

      --candidate-offset <candidate_offset>
          The candidates' --offset when a section is named.

```

Get genetic variants. Sources: alphagenome, car, civic, clinvar, dbsnp, erepo, gnomad, gwas, hotspots, mutalyzer, myvariant, oncokb, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset page the named section, else the candidates; --candidate-limit and --candidate-offset page the candidates when a section is named.

- `--build`: Assembly
MyVariant identity assembly defaults to GRCh38; chromosome genomic HGVS requires an explicit build. Value form: string; example: --build GRCh37.
- `--civic-cursor`: Cursor
Source CIViC cursor, retained unchanged. Only with section civic or all. Value form: string; example: --civic-cursor <cursor from next>.
- `--civic-kind`: Claims
Source CIViC claim collection within the selected profile. Only with section civic or all. Value form: string; example: --civic-kind evidence.
- `--civic-profile`: Selected CIViC molecular profile for source claim paging. Only with section civic or all. Value form: integer; example: --civic-profile 12.
- `--clinvar-kind`: Kind
ClinVar record kind: vcv, rcv or scv (one row per submission per classification area); the section total counts only that kind. Only with section clinvar or all. Value form: string; example: --clinvar-kind scv.
- `--disease`: Disease
CIViC disease name text; CIViC matches it natively against evidence and assertion diseases. Only with section civic or all. Value form: string; example: --disease melanoma.
- `--drug`: Drug
CIViC therapy name text; CIViC matches it natively against evidence and assertion therapies. Only with section civic or all. Value form: string; example: --drug trametinib.
- `--evidence-level`: A–E
Source CIViC evidence levels; repeat to include several levels.
Only with --source civic on get drug, and the civic section on get variant. Value form: repeatable values (repeat the flag); example: --evidence-level A.
- `--evidence-significance`: Significance
Source CIViC evidence significance, such as resistance or sensitivityresponse.
Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-significance resistance.
- `--evidence-status`: Status
Defaults to accepted and submitted. Also filters assertions.
Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-status submitted.
- `input`: Variant ID, RCV/SCV, or gene and protein. With civic alone, use a CIViC profile ID or exact name.
Form: get variant INPUT SECTION...; not --input.
- `--limit`: Candidate rows per page. Value form: integer; example: --limit 1.
- `--offset`: Candidate rows to skip in source order. Value form: integer; example: --offset 1.
- `--resolver`: Resolver.
Resolver for reference-qualified notation; never repairs the input locally. Value form: string; example: --resolver variantvalidator.
- `section`: Sections.
Form: get variant INPUT SECTION...; not --section.
- `--section-limit`: Rows per named source section page; omitted uses the source default. Value form: integer; example: --section-limit 50.
- `--section-offset`: Source rows to skip independently of identity candidate paging. Value form: integer; example: --section-offset 0.
- `--tumor-type`: Tumor
Explicit tumor context for keyed OncoKB annotation. Value form: string; example: --tumor-type Melanoma.
- `--candidate-limit`: The candidates' --limit when a section is named. Value form: string; example: --candidate-limit <candidate-limit> (syntax; replace the placeholder with your retained value).
- `--candidate-offset`: The candidates' --offset when a section is named. Value form: string; example: --candidate-offset <candidate-offset> (syntax; replace the placeholder with your retained value).

Named source sections; omitted by default. Each calls its own source. all keeps bounded pages and source skips; it never enables a missing key.

- `clinvar`: ClinVar source assertions.
- `erepo`: ClinGen source assertions.
- `population`: Queries gnomad_r4 release 4.1.0 (GRCh38) for nuclear short variants. Mitochondrial, structural, copy-number and tandem-repeat variants are out of scope.
- `gwas`: GWAS Catalog associations.
- `civic`: CIViC molecular-profile evidence.
- `alphagenome`: Keyed AlphaGenome source numeric scorer values.
- `oncokb`: Keyed OncoKB annotation with explicit tumor context and build.
- `hotspots`: Cancer Hotspots candidate residue counts; no established exact allele join or clinical actionability.
- `predict`: MyVariant source predictor scores.
- `conservation`: MyVariant conservation scores.
- `cosmic`: Historical COSMIC fragments carried by MyVariant; parent-to-fragment allele identity remains unverified.
- `all`: Every implemented variant section.

## biomcp author

```text
Read papers attributed to a source author record.

Usage: biomcp author [OPTIONS] <COMMAND>

Commands:
  papers  One exact source record's publication window. ORCID sends its whole public works list in one reply and pages groups locally.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read papers attributed to a source author record.


## biomcp author papers

```text
One exact source record's publication window. ORCID sends its whole public works list in one reply and pages groups locally.

Usage: biomcp author papers [OPTIONS] <id> [section]

Arguments:
  <id>
          Exact qualified source record.

  [section]
          Detailed disclosure when requested; help author papers

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --full[=<full>]
          Legacy alias for details; normalized on construction.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

  -l, --limit <limit>
          Bounded row count.

      --offset <offset>
          Source or retained collection offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List an author's research papers. Sources: orcid, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

- `--full`: Legacy alias for details; normalized on construction. Value form: boolean; example: --full.
- `id`: Exact qualified source record.
Form: author papers ID SECTION; not --id.
- `--limit`: Bounded row count. Value form: integer; example: --limit 5.
- `--offset`: Source or retained collection offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `section`: Detailed disclosure when requested… (full rule with the sections).
Form: author papers ID SECTION; not --section.

Detailed disclosure when requested.

- `details`: Source detailed metadata for the same paper window.

## biomcp cell-line

```text
Read source cell line assay counts.

Usage: biomcp cell-line [OPTIONS] <COMMAND>

Commands:
  assay-count  A separate assay-count request, never implicit in metadata or all.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read source cell line assay counts.


## biomcp cell-line assay-count

```text
A separate assay-count request, never implicit in metadata or all.

Usage: biomcp cell-line assay-count [OPTIONS] <id>

Arguments:
  <id>
          Exact ChEMBL cell identity returned by metadata.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get a cell line's ChEMBL assay count. Sources: chembl.

- `id`: Exact ChEMBL cell identity returned by metadata.
Form: cell-line assay-count ID; not --id.

## biomcp protein

```text
Read protein sequences, features and source relationships.

Usage: biomcp protein [OPTIONS] <COMMAND>

Commands:
  features         Page five source UniProt features by exact type and displayed residue. No variant effect or clinical meaning is inferred; no bioinformatics tool runs.
  isoforms         Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.
  domains          Page five source InterPro matches with original types and fragments. No structure or clinical meaning is inferred; no bioinformatics tool runs.
  complexes        Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.
  complex-members  Page five participants of a human Complex Portal complex containing the anchor. No interaction or clinical meaning is inferred; no bioinformatics tool runs.
  structures       Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.
  sequence         Read one complete source sequence for an exact source accession.
                   No variant effect, structure or clinical meaning is inferred; no bioinformatics tool runs.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read protein sequences, features and source relationships.


## biomcp protein features

```text
Page five source UniProt features by exact type and displayed residue. No variant effect or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein features [OPTIONS] <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Five rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --position <position>
          Source one-based residue; zero fails during deserialization.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --type <type>
          Exact UniProt source label, without an alias map.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get protein features by residue or region. Sources: hgnc, uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--position`: Source one-based residue; zero fails during deserialization. Value form: integer; example: --position 1.
- `--type`: Exact UniProt source label, without an alias map. Value form: string; example: --type 'Transit peptide'.

## biomcp protein isoforms

```text
Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein isoforms [OPTIONS] <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Five rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get protein isoforms and alternative products. Sources: hgnc, uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp protein domains

```text
Page five source InterPro matches with original types and fragments. No structure or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein domains [OPTIONS] <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Five rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --type <type>
          Exact source InterPro type, not a normalized domain label.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get protein domains and families from InterPro. Sources: interpro.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--type`: Exact source InterPro type, not a normalized domain label. Value form: string; example: --type <type> (syntax; replace the placeholder with your retained value).

## biomcp protein complexes

```text
Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein complexes [OPTIONS] <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Five rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List human Complex Portal complexes. Sources: complex-portal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp protein complex-members

```text
Page five participants of a human Complex Portal complex containing the anchor. No interaction or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein complex-members [OPTIONS] --complex <complex> <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --complex <complex>
          Exact complex whose source participants contain the anchor.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Five rows by default, at most 200.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Members of human complexes. Sources: complex-portal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--complex`: Exact complex whose source participants contain the anchor. Value form: string; example: --complex=CPX-715.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset=1.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp protein structures

```text
Page five isoforms, human Complex Portal matches or PDB links. Source identities stay separate. No structure, interaction or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein structures [OPTIONS] <accession>

Arguments:
  <accession>
          Exact source protein sequence identity.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Five rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Source or retained page offset.

      --pool <pool>
          Retained collection identity.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get protein structure references from PDB. Sources: hgnc, uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `accession`: Exact source protein sequence identity.
Form: ACCESSION; not --accession.
- `--limit`: Five rows by default, at most 200. Value form: integer; example: --limit 1.
- `--offset`: Source or retained page offset. Value form: integer; example: --offset 0.
- `--pool`: Retained collection identity. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp protein sequence

```text
Read one complete source sequence for an exact source accession.
No variant effect, structure or clinical meaning is inferred; no bioinformatics tool runs.

Usage: biomcp protein sequence [OPTIONS] <isoform>

Arguments:
  <isoform>
          Exact isoform or base accession; no canonical suffix is synthesized.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get a source protein sequence. Sources: uniprot.

- `isoform`: Exact isoform or base accession; no canonical suffix is synthesized.
Form: ISOFORM; not --isoform.

## biomcp pathway

```text
Read pathway genes and source events.

Usage: biomcp pathway [OPTIONS] <COMMAND>

Commands:
  genes   Read Reactome references or distinct WikiPathways genes. Both count mapped HGNC genes and unmapped gene products before paging. Reactome gives its release, and details shows physical contexts. No enrichment, therapy, response or actionability.
  events  Read Reactome event objects and unresolved source integer references in source order. Membership names a source and release; it implies no therapy, response or actionability. No enrichment is calculated.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read pathway genes and source events.


## biomcp pathway genes

```text
Read Reactome references or distinct WikiPathways genes. Both count mapped HGNC genes and unmapped gene products before paging. Reactome gives its release, and details shows physical contexts. No enrichment, therapy, response or actionability.

Usage: biomcp pathway genes [OPTIONS] <id> [details]

Arguments:
  <id>
          Checked source-owned human pathway identity.

  [details]
          Include every physical entity context for these references; never clips source text.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --gene-products[=<gene_products>]
          Keep only Reactome gene-product references. The left_out field counts the rest by namespace. WikiPathways already returns distinct HGNC genes.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

  -l, --limit <limit>
          Five complete relation rows by default, at most 200.

      --offset <offset>
          Offset within the retained selected relation.

      --pool <pool>
          Immutable relation snapshot.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List genes in a biological pathway. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `details`: Include every physical entity context for these references; never clips source text.
Form: pathway genes ID DETAILS; not --details.
- `--gene-products`: Keep only Reactome gene-product references. The left_out field counts the rest by namespace. WikiPathways already returns distinct HGNC genes. Value form: boolean; example: --gene-products.
- `id`: Checked source-owned human pathway identity.
Form: pathway genes ID DETAILS; not --id.
- `--limit`: Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50.
- `--offset`: Offset within the retained selected relation. Value form: integer; example: --offset 0.
- `--pool`: Immutable relation snapshot. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp pathway events

```text
Read Reactome event objects and unresolved source integer references in source order. Membership names a source and release; it implies no therapy, response or actionability. No enrichment is calculated.

Usage: biomcp pathway events [OPTIONS] <id>

Arguments:
  <id>
          Human Reactome pathway ID (R-HSA-…).

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

  -l, --limit <limit>
          Five complete relation rows by default, at most 200.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Offset within the retained selected relation.

      --pool <pool>
          Immutable relation snapshot.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List events within a biological pathway. Sources: reactome.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `id`: Human Reactome pathway ID (R-HSA-…).
Form: pathway events ID; not --id.
- `--limit`: Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50.
- `--offset`: Offset within the retained selected relation. Value form: integer; example: --offset 0.
- `--pool`: Immutable relation snapshot. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp article

```text
Read article text, references, citations and files.

Usage: biomcp article [OPTIONS] <COMMAND>

Commands:
  supplement         Read a checked supplement file or page its original rows.
  pdf                Download one publisher PDF to an explicit file or existing folder.
  text               Read body text. A bare PMID starts at part 1.
  citations          Page the citing or referenced PubMed papers of one checked PMID.
  references         Page the citing or referenced PubMed papers of one checked PMID.
  citation-evidence  Read every source context and optional explicit full-text citation paragraph.
  recommendations    Recommendations in the source's recent-paper pool order.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read article text, references, citations and files.


## biomcp article supplement

```text
Read a checked supplement file or page its original rows.

Usage: biomcp article supplement [OPTIONS] <input> <file>

Arguments:
  <input>
          A PubMed ID such as 39214094 or a PMC ID such as PMC5606870.

  <file>
          Exact file name from the supplements section.

Options:
      --find <find>
          Exact case-insensitive needle.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Matching-row or text-fragment offset.

      --replace[=<replace>]
          Replace an existing destination only when explicitly requested with save.

          [default: false]
          [possible values: true, false]

      --rows <rows>
          Inclusive original row range.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --save <save>
          Save the whole original document to an explicit file or existing folder. Example: --save article-output.

      --sheet <sheet>
          Sheet name for row selection.

      --variant <variant>
          Explicit protein substitution.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read a research article supplementary file. Sources: pmc-oa, pubmed.
Options apply to every listed source unless noted.
Paging: --offset.

- `file`: Exact file name from the supplements section.
Form: INPUT FILE; not --file.
- `--find`: Exact case-insensitive needle. Value form: string; example: --find F1761I.
- `input`: A PubMed ID such as 39214094 or a PMC ID such as PMC5606870.
Form: INPUT FILE; not --input.
- `--offset`: Matching-row or text-fragment offset. Value form: integer; example: --offset 3.
- `--replace`: Replace an existing destination only when explicitly requested with save. Value form: boolean; example: --replace.
- `--rows`: Inclusive original row range. Value form: string; example: --rows 84-86.
- `--save`: Save the whole original document to an explicit file or existing folder. Value form: string; example: --save article-output.
- `--sheet`: Sheet name for row selection. Value form: string; example: --sheet ST2.
- `--variant`: Explicit protein substitution. Value form: string; example: --variant P245S.

## biomcp article pdf

```text
Download one publisher PDF to an explicit file or existing folder.

Usage: biomcp article pdf [OPTIONS] --save <save> <input>

Arguments:
  <input>
          A PubMed ID such as 39214094, a PMC ID such as PMC5606870, a DOI such as 10.64898/2026.09.05.749365, or a Europe PMC preprint ID such as PPR1295425.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --replace[=<replace>]
          Replace an existing file only when explicitly requested.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --save <save>
          Destination file or existing folder.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Save a research article PDF. Sources: semantic-scholar.
Options apply to every listed source unless noted.

- `input`: A PubMed ID such as 39214094, a PMC ID such as PMC5606870, a DOI such as 10.64898/2026.09.05.749365, or a Europe PMC preprint ID such as PPR1295425.
Form: INPUT; not --input.
- `--replace`: Replace an existing file only when explicitly requested. Value form: boolean; example: --replace.
- `--save`: Destination file or existing folder. Value form: string; example: --save owned.pdf.

## biomcp article text

```text
Read body text. A bare PMID starts at part 1.

Usage: biomcp article text [OPTIONS] <input>

Arguments:
  <input>
          A PubMed ID such as 39214094, a PMC ID such as PMC5606870, or a Europe PMC preprint ID such as PPR1295425.

Options:
      --find <find>
          Case-insensitive exact text to find.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Number of matching rows already returned.

      --part <part>
          One-based body part. Bare PMIDs start at 1. Other IDs default to the abstract card.

      --replace[=<replace>]
          Replace an existing destination only when explicitly requested with save.

          [default: false]
          [possible values: true, false]

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --save <save>
          Save the whole original document to an explicit file or existing folder. Example: --save article-output.

      --variant <variant>
          Explicit checked protein substitution. Example: --variant p.V600E.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read body text. A bare PMID starts at part 1. Sources: europepmc, pmc-oa, pubmed.
Options apply to every listed source unless noted.
Paging: --offset.

- `--find`: Case-insensitive exact text to find. Value form: string; example: --find AXIN2.
- `input`: A PubMed ID such as 39214094, a PMC ID such as PMC5606870, or a Europe PMC preprint ID such as PPR1295425.
Form: INPUT; not --input.
- `--offset`: Number of matching rows already returned. Value form: integer; example: --offset 0.
- `--part`: One-based body part. Bare PMIDs start at 1. Other IDs default to the abstract card. Value form: integer; example: --part 1.
- `--replace`: Replace an existing destination only when explicitly requested with save. Value form: boolean; example: --replace.
- `--save`: Save the whole original document to an explicit file or existing folder. Value form: string; example: --save article-output.
- `--variant`: Explicit checked protein substitution. Value form: string; example: --variant p.V600E.

## biomcp article citations

```text
Page the citing or referenced PubMed papers of one checked PMID.

Usage: biomcp article citations [OPTIONS] <pmid>

Arguments:
  <pmid>
          PMID, PMC or DOI; iCite accepts only a PMID.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Maximum papers on one page.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Number of pool items to skip.

      --pool <pool>
          Fixed snapshot from an earlier page.

      --source <source>
          Graph source; default iCite.

          iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List research papers citing an article. Sources: europepmc, icite, pubmed, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--limit`: Maximum papers on one page. Value form: integer; example: --limit 1.
- `--offset`: Number of pool items to skip. Value form: integer; example: --offset 0.
- `pmid`: PMID, PMC or DOI; iCite accepts only a PMID.
Form: PMID; not --pmid.
- `--pool`: Fixed snapshot from an earlier page. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--source`: Graph source; default iCite.

iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order. Value form: string; example: --source semantic-scholar.

## biomcp article references

```text
Page the citing or referenced PubMed papers of one checked PMID.

Usage: biomcp article references [OPTIONS] <pmid>

Arguments:
  <pmid>
          PMID, PMC or DOI; iCite accepts only a PMID.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Maximum papers on one page.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Number of pool items to skip.

      --pool <pool>
          Fixed snapshot from an earlier page.

      --source <source>
          Graph source; default iCite.

          iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List research papers referenced by an article. Sources: europepmc, icite, pubmed, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--limit`: Maximum papers on one page. Value form: integer; example: --limit 1.
- `--offset`: Number of pool items to skip. Value form: integer; example: --offset 112.
- `pmid`: PMID, PMC or DOI; iCite accepts only a PMID.
Form: PMID; not --pmid.
- `--pool`: Fixed snapshot from an earlier page. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `--source`: Graph source; default iCite.

iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order. Value form: string; example: --source semantic-scholar.

## biomcp article citation-evidence

```text
Read every source context and optional explicit full-text citation paragraph.

Usage: biomcp article citation-evidence [OPTIONS] <citing> <cited>

Arguments:
  <citing>
          Citing PMID, PMC identity or DOI.

  <cited>
          Cited PMID, PMC identity or DOI.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --fulltext[=<fulltext>]
          Include the citing paper's own explicit reference paragraphs.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --offset <offset>
          Context fragment position returned by the advancing step.

      --paragraph-offset <paragraph_offset>
          Full-text fragment position returned by the advancing step.

      --pool <pool>
          Stored checked source scan and original hit positions.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get research article citation evidence. Sources: pmc-oa, pubmed, semantic-scholar.
Options apply to every listed source unless noted.
Paging: --offset.

- `cited`: Cited PMID, PMC identity or DOI.
Form: CITING CITED; not --cited.
- `citing`: Citing PMID, PMC identity or DOI.
Form: CITING CITED; not --citing.
- `--fulltext`: Include the citing paper's own explicit reference paragraphs. Value form: boolean; example: --fulltext.
- `--offset`: Context fragment position returned by the advancing step. Value form: integer; example: --offset 0.
- `--paragraph-offset`: Full-text fragment position returned by the advancing step. Value form: integer; example: --paragraph-offset 0.
- `--pool`: Stored checked source scan and original hit positions. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).

## biomcp article recommendations

```text
Recommendations in the source's recent-paper pool order.

Usage: biomcp article recommendations [OPTIONS] <seeds>...

Arguments:
  <seeds>...
          One to ten positive papers: PubMed IDs, PMC IDs or DOIs.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --limit <limit>
          Maximum recommendations requested, in source order.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --negative <negative>...
          Up to ten negative papers: PubMed IDs, PMC IDs or DOIs.

      --offset <offset>
          Stored recommendations to skip.

      --pool <pool>
          Fixed recommendation pool.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get related research article recommendations. Sources: semantic-scholar.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--limit`: Maximum recommendations requested, in source order. Value form: integer; example: --limit 5.
- `--negative`: Up to ten negative papers: PubMed IDs, PMC IDs or DOIs. Value form: repeatable values (repeat the flag); example: --negative 33433946.
- `--offset`: Stored recommendations to skip. Value form: integer; example: --offset 1.
- `--pool`: Fixed recommendation pool. Value form: string; example: --pool <pool> (syntax; replace the placeholder with your retained value).
- `seeds`: One to ten positive papers: PubMed IDs, PMC IDs or DOIs.
Form: SEEDS...; not --seeds.

## biomcp trial

```text
Read trial groups and public documents.

Usage: biomcp trial [OPTIONS] <COMMAND>

Commands:
  document  Read or save a listed trial PDF (25 MiB, 100 pages per read).

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read trial groups and public documents.


## biomcp trial document

```text
Read or save a listed trial PDF (25 MiB, 100 pages per read).

Usage: biomcp trial document [OPTIONS] <input> <file>

Arguments:
  <input>
          NCT ID.

  <file>
          Listed PDF name.

Options:
      --find <find>
          Find a phrase, ignoring case.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --page-start <page_start>
          First PDF page (default 1).

      --replace[=<replace>]
          Overwrite.

          [default: false]
          [possible values: true, false]

      --save <save>
          Save to a file or folder.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --section-offset <section_offset>
          Part or hit offset from 0.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read a trial PDF. Sources: ctgov.
Paging: --offset = --section-offset.

- `file`: Listed PDF name.
- `--find`: Find a phrase, ignoring case. Value form: string; try race.
- `input`: NCT ID.
- `--page-start`: First PDF page (default 1). Value form: integer; try 301.
- `--replace`: Overwrite. Value form: boolean.
- `--save`: Save to a file or folder. Value form: string; try protocol.pdf.
- `--section-offset`: Part or hit offset from 0. Value form: integer; try 0.

## biomcp variant

```text
Read source variant assertions, populations and recurrence.

Usage: biomcp variant [OPTIONS] <COMMAND>

Commands:
  assertions  Page assertions from one explicitly selected evidence source.
  population  Queries gnomad_r4 release 4.1.0 (GRCh38) for nuclear short variants. Mitochondrial, structural, copy-number and tandem-repeat variants are out of scope.
  recurrence  Observe exact-allele samples within one caller-selected source page.
  normalize   Send unchanged reference-qualified notation to explicitly named services.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Read source variant assertions, populations and recurrence.


## biomcp variant assertions

```text
Page assertions from one explicitly selected evidence source.

Usage: biomcp variant assertions [OPTIONS] --source <source> <input>

Arguments:
  <input>
          Supported variant ID; resolves one ClinVar Variation ID or ERepo CAid through the shared resolver.

Options:
      --assertion <assertion>
          Source assertion accession or document ID.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --build <build>
          Identity lookup assembly; omitted uses the shared GRCh38 default.

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --kind <kind>
          ClinVar record kind to keep: vcv, rcv or scv (one row per submission per classification area); the total counts only that kind. Only with --source clinvar.

      --limit <limit>
          Assertions per page; omitted uses the source default.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offset <offset>
          Assertions to skip in source order.

      --source <source>
          One source assertion source; shared identity conversion precedes source access when needed.

      --version <version>
          VCV archive or ERepo document version; RCV/SCV selectors match a returned source version.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get genetic variant assertions from ClinVar or ClinGen. Sources: clinvar, erepo.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--assertion`: Source assertion accession or document ID. Value form: string; example: --assertion SCV000893740.
- `--build`: Identity lookup assembly; omitted uses the shared GRCh38 default. Value form: string; example: --build GRCh37.
- `input`: Supported variant ID; resolves one ClinVar Variation ID or ERepo CAid through the shared resolver.
Form: variant assertions INPUT; not --input.
- `--kind`: ClinVar record kind to keep: vcv, rcv or scv (one row per submission per classification area); the total counts only that kind. Only with --source clinvar. Value form: string; example: --kind scv.
- `--limit`: Assertions per page; omitted uses the source default. Value form: integer; example: --limit 50.
- `--offset`: Assertions to skip in source order. Value form: integer; example: --offset 50.
- `--source`: One source assertion source; shared identity conversion precedes source access when needed. Value form: string; example: --source clinvar.
- `--version`: VCV archive or ERepo document version; RCV/SCV selectors match a returned source version. Value form: string; example: --version 1.0.0.

## biomcp variant population

```text
Queries gnomad_r4 release 4.1.0 (GRCh38) for nuclear short variants. Mitochondrial, structural, copy-number and tandem-repeat variants are out of scope.

Usage: biomcp variant population [OPTIONS] <input>

Arguments:
  <input>
          Exact published allele identity; ambiguous candidates must first be selected.

Options:
      --build <build>
          Explicit source assembly when required by identity input.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --detail[=<detail>]
          Read source ancestry groups; overlaps stay separate.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --limit <limit>
          Maximum rows per page.

      --offset <offset>
          Source rows to skip.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --resolver <resolver>
          Resolver for reference-qualified input.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

gnomad_r4 release 4.1.0 (GRCh38). Sources: car, gnomad, mutalyzer, myvariant, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--build`: Explicit source assembly when required by identity input. Value form: string; example: --build GRCh38.
- `--detail`: Read source ancestry groups; overlaps stay separate. Value form: boolean; example: --detail.
- `input`: Exact published allele identity; ambiguous candidates must first be selected.
Form: variant population INPUT; not --input.
- `--limit`: Maximum rows per page. Value form: integer; example: --limit 3.
- `--offset`: Source rows to skip. Value form: integer; example: --offset 10.
- `--resolver`: Resolver for reference-qualified input. Value form: string; example: --resolver variantvalidator.

## biomcp variant recurrence

```text
Observe exact-allele samples within one caller-selected source page.

Usage: biomcp variant recurrence [OPTIONS] --gene <gene> --profile <profile> --sample-set <sample_set> --source <source> --study <study> <input>

Arguments:
  <input>
          Variant identity resolving to one unique source-qualified genomic replacement with nonempty reference and alternate alleles (pure insertions and deletions are unavailable).

Options:
      --build <build>
          Identity lookup assembly; omitted uses the shared GRCh38 default.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --gene <gene>
          HGNC symbol resolved to the source's Entrez gene identifier.

      --limit <limit>
          Source mutation rows per page, including excluded alleles.

      --page <page>
          Zero-based source page.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --profile <profile>
          Explicit mutation molecular profile.

      --sample-set <sample_set>
          Explicit sample list; selected size is never an allele denominator.

      --source <source>
          Explicit cohort source.

      --study <study>
          Explicit study; there is no default cohort.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Get genetic variant observations in a cohort. Sources: cbioportal.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --page.

- `--build`: Identity lookup assembly; omitted uses the shared GRCh38 default. Value form: string; example: --build GRCh37.
- `--gene`: HGNC symbol resolved to the source's Entrez gene identifier. Value form: string; example: --gene BRAF.
- `input`: Variant identity resolving to one unique source-qualified genomic replacement with nonempty reference and alternate alleles (pure insertions and deletions are unavailable).
Form: variant recurrence INPUT; not --input.
- `--limit`: Source mutation rows per page, including excluded alleles. Value form: integer; example: --limit 3.
- `--page`: Zero-based source page. Value form: integer; example: --page 0.
- `--profile`: Explicit mutation molecular profile. Value form: string; example: --profile msk_impact_2017_mutations.
- `--sample-set`: Explicit sample list; selected size is never an allele denominator. Value form: string; example: --sample-set msk_impact_2017_all.
- `--source`: Explicit cohort source. Value form: string; example: --source cbioportal.
- `--study`: Explicit study; there is no default cohort. Value form: string; example: --study msk_impact_2017.

## biomcp variant normalize

```text
Send unchanged reference-qualified notation to explicitly named services.

Usage: biomcp variant normalize [OPTIONS] --hgvs <hgvs> --source <source>

Options:
      --build <build>
          Caller assembly; required when VariantValidator is selected.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --hgvs <hgvs>
          Reference-qualified HGVS, or chromosome genomic HGVS with an explicit build for CAR.
          Checked for reference and syntax only; no full HGVS parser. After a reference
          mismatch, VariantValidator names the gene's transcripts where the base fits.

      --limit <limit>
          Source mapping rows per service, with typed continuation for remaining rows.

      --offset <offset>
          Source mapping rows to skip per service.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --source <source>
          Explicit service; all preserves independent results without consensus.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Normalize reference-qualified genetic variant HGVS. Sources: car, mutalyzer, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

- `--build`: Caller assembly; required when VariantValidator is selected. Value form: string; example: --build GRCh38.
- `--hgvs`: Reference-qualified HGVS, or chromosome genomic HGVS with an explicit build for CAR.
Checked for reference and syntax only; no full HGVS parser. After a reference
mismatch, VariantValidator names the gene's transcripts where the base fits. Value form: string; example: --hgvs 'NM_004333.4:c.1799T>A'.
- `--limit`: Source mapping rows per service, with typed continuation for remaining rows. Value form: integer; example: --limit 10.
- `--offset`: Source mapping rows to skip per service. Value form: integer; example: --offset 0.
- `--source`: Explicit service; all preserves independent results without consensus. Value form: string; example: --source mutalyzer.

## biomcp sync

```text
Synchronize a local source bundle.

Usage: biomcp sync [OPTIONS] [bundle]

Arguments:
  [bundle]
          Local source bundle to synchronize.

          [default: hgnc]
          [possible values: hgnc, clingen, gencc, wikipathways, cbioportal-studies, ema, ddinter, who-pq, gtr, who-ivd, fda-cdx, orphadata, purple-book, gnomad-constraint-v4.0, gnomad-constraint-v4.1, fda-safety-signals]

Options:
      --file <PATH>
          Import a manually downloaded FDA Purple Book monthly CSV. Purple Book only.

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --xrefs[=<xrefs>]
          Synchronize the OMIM mapping file. Orphadata only.

          [default: false]
          [possible values: true, false]

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Synchronize a local source bundle. Most finish in seconds; ddinter takes about a minute and gtr (252 MB) one to five minutes, depending on the connection. Set sync_timeout_seconds in config.json to change the time limit (default 600).
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

- `bundle`: Local source bundle to synchronize.
Form: sync BUNDLE; not --bundle.
- `--file`: Import a manually downloaded FDA Purple Book monthly CSV. Purple Book only. Value form: string; example: --file <file> (syntax; replace the placeholder with your retained value).
- `--xrefs`: Synchronize the OMIM mapping file. Orphadata only. Value form: boolean; example: --xrefs.

## biomcp skill

```text
Read embedded guidance and worked examples. No source requests. Overview and catalog are bounded by the embedded payload; install and status return one summary. Install writes only inside DIR and refuses symbolic links and parent traversal.

Usage: biomcp skill [OPTIONS] [COMMAND]

Commands:
  list     List embedded worked examples.
  render   Print the canonical agent guide.
  status   Report missing, unmanaged, locally_modified, stale or current guidance.
  install  Install into DIR/skills/biomcp; a skills or biomcp directory is accepted directly. Existing files remain unchanged without --force.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp skill list

```

Read embedded guidance and worked examples. No source requests. Overview and catalog are bounded by the embedded payload; install and status return one summary. Install writes only inside DIR and refuses symbolic links and parent traversal.


## biomcp skill list

```text
List embedded worked examples.

Usage: biomcp skill list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp skill list

```

List embedded worked examples.


## biomcp skill render

```text
Print the canonical agent guide.

Usage: biomcp skill render [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp skill render

```

Print the canonical agent guide.


## biomcp skill status

```text
Report missing, unmanaged, locally_modified, stale or current guidance.

Usage: biomcp skill status [OPTIONS] <directory>

Arguments:
  <directory>
          Directory to inspect or install BioMCP guidance.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp skill status biomcp-guidance

```

Report missing, unmanaged, locally_modified, stale or current guidance.

- `directory`: Directory to inspect or install BioMCP guidance.

## biomcp skill install

```text
Install into DIR/skills/biomcp; a skills or biomcp directory is accepted directly. Existing files remain unchanged without --force.

Usage: biomcp skill install [OPTIONS] <directory>

Arguments:
  <directory>
          Directory to inspect or install BioMCP guidance.

Options:
      --force[=<force>]
          Repair managed files; retain unrelated files.

          [default: false]
          [possible values: true, false]

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp skill install biomcp-guidance

```

Install into DIR/skills/biomcp; a skills or biomcp directory is accepted directly. Existing files remain unchanged without --force.
Options are local to the command and independent of source selection.

- `directory`: Directory to inspect or install BioMCP guidance.
- `--force`: Repair managed files; retain unrelated files. Value form: boolean; example: --force.

## biomcp source

```text
List source names as JSON. No source requests or key reads.

Usage: biomcp source [OPTIONS] [COMMAND]

Commands:
  list  List the source names a hosted request may leave out.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp source list

```

List source names as JSON. No source requests or key reads.


## biomcp source list

```text
List the source names a hosted request may leave out.

Usage: biomcp source list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp source list

```

List the source names a hosted request may leave out.


## biomcp version

```text
Print version; --verbose adds build and path provenance. No source requests or key reads.

Usage: biomcp version [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --verbose[=<verbose>]
          Include commit, target, config and cache paths.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp version

```

Print version; --verbose adds build and path provenance. No source requests or key reads.
Options are local to the command and independent of source selection.

- `--verbose`: Include commit, target, config and cache paths. Value form: boolean; example: --verbose.

## biomcp mcp-config

```text
Print MCP configuration with this executable’s absolute path. JSON formats name their top-level object and retain released client aliases. The codex client prints its shell registration command. No source requests or key reads.

Usage: biomcp mcp-config [OPTIONS]

Options:
      --client <client>
          Choose a JSON client or the codex shell registration command; default mcp-servers.

          [default: mcp-servers]
          [possible values: mcp-servers, servers, codex]

      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp mcp-config

```

Print MCP configuration with this executable’s absolute path. JSON formats name their top-level object and retain released client aliases. The codex client prints its shell registration command. No source requests or key reads.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

- `--client`: Choose a JSON client or the codex shell registration command; default mcp-servers. Value form: string; example: --client mcp-servers.

## biomcp health

```text
Report source terms and bounded reachability.

Usage: biomcp health [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp health --offline

```

Report publisher terms and bounded source reachability; at most one page for each implemented source.


## biomcp store

```text
Manage local cached replies and snapshots.

Usage: biomcp store [OPTIONS] <COMMAND>

Commands:
  clean

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Manage local cached replies and snapshots.


## biomcp store clean

```text
Usage: biomcp store clean [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp store clean

```

Remove expired replies, pools and snapshots and older incompatible cache files. Return removal counts in one bounded reply. Fresh state and bundles remain.


## biomcp key

```text
Register and manage source credentials without showing values.

Usage: biomcp key [OPTIONS] <COMMAND>

Commands:
  list    List source credentials and their origins without showing values.
  set
  check   Check one configured key with its publisher. Show whether it works and why a check failed.
  remove

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp key list

```

Register and manage source credentials without showing values.


## biomcp key list

```text
List source credentials and their origins without showing values.

Usage: biomcp key list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp key list

```

List source credentials and their origins without showing values.


## biomcp key set

```text
Usage: biomcp key set [OPTIONS] <source>

Arguments:
  <source>
          Source credential name to register or remove.

          [possible values: ncbi, semantic-scholar, orcid, oncokb, alphagenome, nci, openfda]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --replace[=<replace>]
          Replace an existing stored credential.

          [default: false]
          [possible values: true, false]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp help key set

```

Register one credential from a no-echo prompt or one standard-input line. Use --config PATH to choose the configuration file.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

- `source`: Source credential name to register or remove.
Form: key set SOURCE; not --source.
- `--replace`: Replace an existing stored credential. Value form: boolean; example: --replace.

## biomcp key check

```text
Check one configured key with its publisher. Show whether it works and why a check failed.

Usage: biomcp key check [OPTIONS] <source>

Arguments:
  <source>
          Source to check.

          [possible values: ncbi, semantic-scholar, alphagenome, nci, openfda, ctgov]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp help key check

```

Check one configured key with its publisher. Show whether it works and why a check failed.
Listed choices accept any letter case; replies use their listed spelling.

- `source`: Source to check.
Form: key check SOURCE; not --source.

## biomcp key remove

```text
Usage: biomcp key remove [OPTIONS] <source>

Arguments:
  <source>
          Source credential name to register or remove.

          [possible values: ncbi, semantic-scholar, orcid, oncokb, alphagenome, nci, openfda]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp key remove oncokb

```

Remove a stored credential while preserving other settings.
Listed choices accept any letter case; replies use their listed spelling.

- `source`: Source credential name to register or remove.
Form: key remove SOURCE; not --source.

## biomcp serve

```text
Serve MCP over standard input or HTTP.

Usage: biomcp serve [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --tool-mode <tool-mode>
          Offer typed tools, or single for the biomcp CLI-argument tool with search and fetch; default typed.

          [possible values: single, typed]

      --catalog <catalog>
          Choose the typed MCP catalog. Compact lists search_tools and call_tool. Full lists every tool. Default compact.

          [possible values: full, compact]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --hosted[=<hosted>]
          Serve behind a hosting front end; requires --http. Refuses host file saves, health details and store or key changes over MCP.

          [default: false]
          [possible values: true, false]

      --rate-share <rate-share>
          Use this share of keyed source rates in hosted mode (greater than 0, at most 1).

          [default: 1]

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --saved-folder <DIR>
          Keep each account's saved work in hosted mode under DIR, in the folder its account header names.

      --http [<http>]
          Listen on an HTTP address; omit its value for the loopback default.

      --http-max-calls <http_max_calls>
          Limit tool calls in flight. Example: --http-max-calls 8.

      --http-max-connections <http_max_connections>
          Limit open HTTP connections; must cover --http-max-calls. Example: --http-max-connections 64.

      --allow-host <allow-host>
          Allow an HTTP Host authority; required for non-loopback listeners. Example: --allow-host api.example.org.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

Example: biomcp help serve

```

Serve MCP over stdio or --http [ADDR]. Non-loopback binds require --allow-host HOST or http.allowed_hosts; neither authenticates callers. HTTP refuses sync, store clean and --fresh. Stdio saves refuse --replace. --hosted requires --http and refuses file saves, health details, sync, store clean, --fresh and key commands with a usage.mcp_unavailable error. MCP revisions: 2026-07-28, 2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05 (stdio only). --rate-share scales only keyed hosted source rates. Hosted HTTP calls have bounded work and one whole-call deadline. Send MCP-Protocol-Version on HTTP requests. Without it, initialize uses its requested legacy revision; other requests default to 2025-03-26. Unsupported headers return HTTP 400.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

- `--tool-mode`: Offer typed tools, or single for the biomcp CLI-argument tool with search and fetch; default typed. Value form: string; example: --tool-mode single.
- `--catalog`: Choose the typed MCP catalog. Compact lists search_tools and call_tool. Full lists every tool. Default compact. Value form: string; example: --catalog full.
- `--hosted`: Serve behind a hosting front end; requires --http. Refuses host file saves, health details and store or key changes over MCP. Value form: boolean; example: --hosted.
- `--rate-share`: Use this share of keyed source rates in hosted mode (greater than 0, at most 1). Value form: string; example: --rate-share 1.
- `--saved-folder`: Keep each account's saved work in hosted mode under DIR, in the folder its account header names. Value form: string; example: --saved-folder <saved-folder> (syntax; replace the placeholder with your retained value).
- `--http`: Listen on an HTTP address; omit its value for the loopback default. Value form: string; example: --http 127.0.0.1:8080.
- `--http-max-calls`: Limit tool calls in flight. Value form: string; example: --http-max-calls 8.
- `--http-max-connections`: Limit open HTTP connections; must cover --http-max-calls. Value form: string; example: --http-max-connections 64.
- `--allow-host`: Allow an HTTP Host authority; required for non-loopback listeners. Value form: string; example: --allow-host api.example.org.

## biomcp schema

```text
List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.

Usage: biomcp schema [OPTIONS] [artifact-id]

Arguments:
  [artifact-id]
          Artifact ID to print; omit it to list available schemas.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

JSON reply readers ignore unknown fields and unknown growable enum values within a major. Query schemas remain closed.

Example: biomcp schema
Example: biomcp schema biomcp.help/7

```

List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.

- `artifact-id`: Artifact ID to print; omit it to list available schemas.
Form: schema ARTIFACT-ID; not --artifact-id.

## biomcp help

```text
Describe commands and their arguments.

Usage: biomcp help [OPTIONS] [COMMAND]

Commands:
  search             Show the help for biomcp search.
  get                Show the help for biomcp get.
  author             Show the help for biomcp author.
  cell-line          Show the help for biomcp cell-line.
  protein            Show the help for biomcp protein.
  pathway            Show the help for biomcp pathway.
  article            Show the help for biomcp article.
  trial              Show the help for biomcp trial.
  variant            Show the help for biomcp variant.
  sync               Show the help for biomcp sync.
  skill              Show the help for biomcp skill.
  source             Show the help for biomcp source.
  version            Show the help for biomcp version.
  mcp-config         Show the help for biomcp mcp-config.
  health             Show the help for biomcp health.
  store              Show the help for biomcp store.
  key                Show the help for biomcp key, or name a credential source to show its key settings.
  serve              Show the help for biomcp serve.
  schema             Show the help for biomcp schema.
  biomarker          Show the help for biomcp search biomarker and biomcp get biomarker.
  papers             Show the help for biomcp author papers.
  organization       Show the help for biomcp search organization.
  assay-count        Show the help for biomcp cell-line assay-count.
  gwas               Show the help for biomcp get gwas and biomcp search gwas.
  features           Show the help for biomcp protein features.
  isoforms           Show the help for biomcp protein isoforms.
  domains            Show the help for biomcp protein domains.
  complexes          Show the help for biomcp protein complexes.
  complex-members    Show the help for biomcp protein complex-members.
  structures         Show the help for biomcp protein structures.
  sequence           Show the help for biomcp protein sequence.
  phenotype          Show the help for biomcp search phenotype and biomcp get phenotype.
  genes              Show the help for biomcp pathway genes.
  events             Show the help for biomcp pathway events.
  study              Show the help for biomcp search study and biomcp get study.
  pgx                Show the help for biomcp search pgx and biomcp get pgx.
  diagnostic         Show the help for biomcp search diagnostic and biomcp get diagnostic.
  adverse-event      Show the help for biomcp search adverse-event and biomcp get adverse-event.
  disease            Show the help for biomcp search disease and biomcp get disease.
  drug               Show the help for biomcp search drug and biomcp get drug.
  gene               Show the help for biomcp get gene and biomcp search gene.
  supplement         Show the help for biomcp article supplement.
  pdf                Show the help for biomcp article pdf.
  text               Show the help for biomcp article text.
  citations          Show the help for biomcp article citations.
  references         Show the help for biomcp article references.
  citation-evidence  Show the help for biomcp article citation-evidence.
  recommendations    Show the help for biomcp article recommendations.
  document           Show the help for biomcp trial document.
  assertions         Show the help for biomcp variant assertions.
  population         Show the help for biomcp variant population.
  recurrence         Show the help for biomcp variant recurrence.
  normalize          Show the help for biomcp variant normalize.
  grant              Show the help for biomcp search grant.
  help               Show the help for a help page, such as biomcp help help get gene.
  network            Show the network settings proxy and ca_bundle.
  sources            Show every source and carried field, the groups that turn sources off, and each publisher's terms.
  config             Show how to turn sources and source groups off in config.json or with --disable-sources.
  exit               Explain process exit and error codes.
  questions          List every command by the question it answers.
  examples           Show each use case's first call in CLI and typed form.
  relations          Map entities through sections and search filters.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Print generated command help.

- `command`: Command path or discovery topic to describe.
Form: help COMMAND; not --command.

## biomcp help search

```text
Show the help for biomcp search.

Usage: biomcp help search [OPTIONS] [COMMAND]

Commands:
  biomarker      Show the help for biomcp search biomarker.
  author         Show the help for biomcp search author.
  organization   Show the help for biomcp search organization.
  cell-line      Show the help for biomcp search cell-line.
  gwas           Show the help for biomcp search gwas.
  protein        Show the help for biomcp search protein.
  phenotype      Show the help for biomcp search phenotype.
  pathway        Show the help for biomcp search pathway.
  study          Show the help for biomcp search study.
  pgx            Show the help for biomcp search pgx.
  diagnostic     Show the help for biomcp search diagnostic.
  adverse-event  Show the help for biomcp search adverse-event.
  disease        Show the help for biomcp search disease.
  drug           Show the help for biomcp search drug.
  gene           Show the help for biomcp search gene.
  article        Show the help for biomcp search article.
  trial          Show the help for biomcp search trial.
  variant        Show the help for biomcp search variant.
  grant          Show the help for biomcp search grant.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search.


## biomcp help search biomarker

```text
Show the help for biomcp search biomarker.

Usage: biomcp help search biomarker [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search biomarker.


## biomcp help search author

```text
Show the help for biomcp search author.

Usage: biomcp help search author [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search author.


## biomcp help search organization

```text
Show the help for biomcp search organization.

Usage: biomcp help search organization [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search organization.


## biomcp help search cell-line

```text
Show the help for biomcp search cell-line.

Usage: biomcp help search cell-line [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search cell-line.


## biomcp help search gwas

```text
Show the help for biomcp search gwas.

Usage: biomcp help search gwas [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search gwas.


## biomcp help search protein

```text
Show the help for biomcp search protein.

Usage: biomcp help search protein [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search protein.


## biomcp help search phenotype

```text
Show the help for biomcp search phenotype.

Usage: biomcp help search phenotype [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search phenotype.


## biomcp help search pathway

```text
Show the help for biomcp search pathway.

Usage: biomcp help search pathway [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search pathway.


## biomcp help search study

```text
Show the help for biomcp search study.

Usage: biomcp help search study [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search study.


## biomcp help search pgx

```text
Show the help for biomcp search pgx.

Usage: biomcp help search pgx [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search pgx.


## biomcp help search diagnostic

```text
Show the help for biomcp search diagnostic.

Usage: biomcp help search diagnostic [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search diagnostic.


## biomcp help search adverse-event

```text
Show the help for biomcp search adverse-event.

Usage: biomcp help search adverse-event [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search adverse-event.


## biomcp help search disease

```text
Show the help for biomcp search disease.

Usage: biomcp help search disease [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search disease.


## biomcp help search drug

```text
Show the help for biomcp search drug.

Usage: biomcp help search drug [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search drug.


## biomcp help search gene

```text
Show the help for biomcp search gene.

Usage: biomcp help search gene [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search gene.


## biomcp help search article

```text
Show the help for biomcp search article.

Usage: biomcp help search article [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search article.


## biomcp help search trial

```text
Show the help for biomcp search trial.

Usage: biomcp help search trial [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search trial.


## biomcp help search variant

```text
Show the help for biomcp search variant.

Usage: biomcp help search variant [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search variant.


## biomcp help search grant

```text
Show the help for biomcp search grant.

Usage: biomcp help search grant [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search grant.


## biomcp help get

```text
Show the help for biomcp get.

Usage: biomcp help get [OPTIONS] [COMMAND]

Commands:
  biomarker      Show the help for biomcp get biomarker.
  author         Show the help for biomcp get author.
  cell-line      Show the help for biomcp get cell-line.
  gwas           Show the help for biomcp get gwas.
  protein        Show the help for biomcp get protein.
  phenotype      Show the help for biomcp get phenotype.
  pathway        Show the help for biomcp get pathway.
  study          Show the help for biomcp get study.
  pgx            Show the help for biomcp get pgx.
  diagnostic     Show the help for biomcp get diagnostic.
  adverse-event  Show the help for biomcp get adverse-event.
  disease        Show the help for biomcp get disease.
  drug           Show the help for biomcp get drug.
  gene           Show the help for biomcp get gene.
  article        Show the help for biomcp get article.
  trial          Show the help for biomcp get trial.
  variant        Show the help for biomcp get variant.
  clingen        Show the help for reading ClinGen with biomcp get gene ID clingen.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get.


## biomcp help get biomarker

```text
Show the help for biomcp get biomarker.

Usage: biomcp help get biomarker [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get biomarker.


## biomcp help get author

```text
Show the help for biomcp get author.

Usage: biomcp help get author [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get author.


## biomcp help get cell-line

```text
Show the help for biomcp get cell-line.

Usage: biomcp help get cell-line [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get cell-line.

- `section`: One section of the get command to describe.
Form: help get cell-line SECTION; not --section.

## biomcp help get gwas

```text
Show the help for biomcp get gwas.

Usage: biomcp help get gwas [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get gwas.

- `section`: One section of the get command to describe.
Form: help get gwas SECTION; not --section.

## biomcp help get protein

```text
Show the help for biomcp get protein.

Usage: biomcp help get protein [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get protein.

- `section`: One section of the get command to describe.
Form: help get protein SECTION; not --section.

## biomcp help get phenotype

```text
Show the help for biomcp get phenotype.

Usage: biomcp help get phenotype [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get phenotype.

- `section`: One section of the get command to describe.
Form: help get phenotype SECTION; not --section.

## biomcp help get pathway

```text
Show the help for biomcp get pathway.

Usage: biomcp help get pathway [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get pathway.

- `section`: One section of the get command to describe.
Form: help get pathway SECTION; not --section.

## biomcp help get study

```text
Show the help for biomcp get study.

Usage: biomcp help get study [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get study.

- `section`: One section of the get command to describe.
Form: help get study SECTION; not --section.

## biomcp help get pgx

```text
Show the help for biomcp get pgx.

Usage: biomcp help get pgx [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get pgx.

- `section`: One section of the get command to describe.
Form: help get pgx SECTION; not --section.

## biomcp help get diagnostic

```text
Show the help for biomcp get diagnostic.

Usage: biomcp help get diagnostic [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get diagnostic.

- `section`: One section of the get command to describe.
Form: help get diagnostic SECTION; not --section.

## biomcp help get adverse-event

```text
Show the help for biomcp get adverse-event.

Usage: biomcp help get adverse-event [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get adverse-event.

- `section`: One section of the get command to describe.
Form: help get adverse-event SECTION; not --section.

## biomcp help get disease

```text
Show the help for biomcp get disease.

Usage: biomcp help get disease [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get disease.

- `section`: One section of the get command to describe.
Form: help get disease SECTION; not --section.

## biomcp help get drug

```text
Show the help for biomcp get drug.

Usage: biomcp help get drug [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get drug.

- `section`: One section of the get command to describe.
Form: help get drug SECTION; not --section.

## biomcp help get gene

```text
Show the help for biomcp get gene.

Usage: biomcp help get gene [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get gene.

- `section`: One section of the get command to describe.
Form: help get gene SECTION; not --section.

## biomcp help get article

```text
Show the help for biomcp get article.

Usage: biomcp help get article [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get article.

- `section`: One section of the get command to describe.
Form: help get article SECTION; not --section.

## biomcp help get trial

```text
Show the help for biomcp get trial.

Usage: biomcp help get trial [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get trial.

- `section`: One section of the get command to describe.
Form: help get trial SECTION; not --section.

## biomcp help get variant

```text
Show the help for biomcp get variant.

Usage: biomcp help get variant [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get variant.

- `section`: One section of the get command to describe.
Form: help get variant SECTION; not --section.

## biomcp help get clingen

```text
Show the help for reading ClinGen with biomcp get gene ID clingen.

Usage: biomcp help get clingen [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for reading ClinGen with biomcp get gene ID clingen.


## biomcp help author

```text
Show the help for biomcp author.

Usage: biomcp help author [OPTIONS] [COMMAND]

Commands:
  papers  Show the help for biomcp author papers.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp author.


## biomcp help author papers

```text
Show the help for biomcp author papers.

Usage: biomcp help author papers [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp author papers.


## biomcp help cell-line

```text
Show the help for biomcp cell-line.

Usage: biomcp help cell-line [OPTIONS] [COMMAND]

Commands:
  assay-count  Show the help for biomcp cell-line assay-count.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp cell-line.


## biomcp help cell-line assay-count

```text
Show the help for biomcp cell-line assay-count.

Usage: biomcp help cell-line assay-count [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp cell-line assay-count.


## biomcp help protein

```text
Show the help for biomcp protein.

Usage: biomcp help protein [OPTIONS] [COMMAND]

Commands:
  features         Show the help for biomcp protein features.
  isoforms         Show the help for biomcp protein isoforms.
  domains          Show the help for biomcp protein domains.
  complexes        Show the help for biomcp protein complexes.
  complex-members  Show the help for biomcp protein complex-members.
  structures       Show the help for biomcp protein structures.
  sequence         Show the help for biomcp protein sequence.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein.


## biomcp help protein features

```text
Show the help for biomcp protein features.

Usage: biomcp help protein features [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein features.


## biomcp help protein isoforms

```text
Show the help for biomcp protein isoforms.

Usage: biomcp help protein isoforms [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein isoforms.


## biomcp help protein domains

```text
Show the help for biomcp protein domains.

Usage: biomcp help protein domains [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein domains.


## biomcp help protein complexes

```text
Show the help for biomcp protein complexes.

Usage: biomcp help protein complexes [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein complexes.


## biomcp help protein complex-members

```text
Show the help for biomcp protein complex-members.

Usage: biomcp help protein complex-members [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein complex-members.


## biomcp help protein structures

```text
Show the help for biomcp protein structures.

Usage: biomcp help protein structures [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein structures.


## biomcp help protein sequence

```text
Show the help for biomcp protein sequence.

Usage: biomcp help protein sequence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein sequence.


## biomcp help pathway

```text
Show the help for biomcp pathway.

Usage: biomcp help pathway [OPTIONS] [COMMAND]

Commands:
  genes   Show the help for biomcp pathway genes.
  events  Show the help for biomcp pathway events.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp pathway.


## biomcp help pathway genes

```text
Show the help for biomcp pathway genes.

Usage: biomcp help pathway genes [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp pathway genes.


## biomcp help pathway events

```text
Show the help for biomcp pathway events.

Usage: biomcp help pathway events [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp pathway events.


## biomcp help article

```text
Show the help for biomcp article.

Usage: biomcp help article [OPTIONS] [COMMAND]

Commands:
  supplement         Show the help for biomcp article supplement.
  pdf                Show the help for biomcp article pdf.
  text               Show the help for biomcp article text.
  citations          Show the help for biomcp article citations.
  references         Show the help for biomcp article references.
  citation-evidence  Show the help for biomcp article citation-evidence.
  recommendations    Show the help for biomcp article recommendations.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article.


## biomcp help article supplement

```text
Show the help for biomcp article supplement.

Usage: biomcp help article supplement [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article supplement.


## biomcp help article pdf

```text
Show the help for biomcp article pdf.

Usage: biomcp help article pdf [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article pdf.


## biomcp help article text

```text
Show the help for biomcp article text.

Usage: biomcp help article text [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article text.


## biomcp help article citations

```text
Show the help for biomcp article citations.

Usage: biomcp help article citations [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article citations.


## biomcp help article references

```text
Show the help for biomcp article references.

Usage: biomcp help article references [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article references.


## biomcp help article citation-evidence

```text
Show the help for biomcp article citation-evidence.

Usage: biomcp help article citation-evidence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article citation-evidence.


## biomcp help article recommendations

```text
Show the help for biomcp article recommendations.

Usage: biomcp help article recommendations [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article recommendations.


## biomcp help trial

```text
Show the help for biomcp trial.

Usage: biomcp help trial [OPTIONS] [COMMAND]

Commands:
  document  Show the help for biomcp trial document.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp trial.


## biomcp help trial document

```text
Show the help for biomcp trial document.

Usage: biomcp help trial document [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp trial document.


## biomcp help variant

```text
Show the help for biomcp variant.

Usage: biomcp help variant [OPTIONS] [COMMAND]

Commands:
  assertions  Show the help for biomcp variant assertions.
  population  Show the help for biomcp variant population.
  recurrence  Show the help for biomcp variant recurrence.
  normalize   Show the help for biomcp variant normalize.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant.


## biomcp help variant assertions

```text
Show the help for biomcp variant assertions.

Usage: biomcp help variant assertions [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant assertions.


## biomcp help variant population

```text
Show the help for biomcp variant population.

Usage: biomcp help variant population [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant population.


## biomcp help variant recurrence

```text
Show the help for biomcp variant recurrence.

Usage: biomcp help variant recurrence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant recurrence.


## biomcp help variant normalize

```text
Show the help for biomcp variant normalize.

Usage: biomcp help variant normalize [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant normalize.


## biomcp help sync

```text
Show the help for biomcp sync.

Usage: biomcp help sync [OPTIONS] [COMMAND]

Commands:
  hgnc                    Show the help for biomcp sync hgnc.
  clingen                 Show the help for biomcp sync clingen.
  gencc                   Show the help for biomcp sync gencc.
  wikipathways            Show the help for biomcp sync wikipathways.
  cbioportal-studies      Show the help for biomcp sync cbioportal-studies.
  ema                     Show the help for biomcp sync ema.
  ddinter                 Show the help for biomcp sync ddinter.
  who-pq                  Show the help for biomcp sync who-pq.
  gtr                     Show the help for biomcp sync gtr.
  who-ivd                 Show the help for biomcp sync who-ivd.
  fda-cdx                 Show the help for biomcp sync fda-cdx.
  orphadata               Show the help for biomcp sync orphadata.
  purple-book             Show the help for biomcp sync purple-book.
  gnomad-constraint-v4.0  Show the help for biomcp sync gnomad-constraint-v4.0.
  gnomad-constraint-v4.1  Show the help for biomcp sync gnomad-constraint-v4.1.
  fda-safety-signals      Show the help for biomcp sync fda-safety-signals.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync.


## biomcp help sync hgnc

```text
Show the help for biomcp sync hgnc.

Usage: biomcp help sync hgnc [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync hgnc.


## biomcp help sync clingen

```text
Show the help for biomcp sync clingen.

Usage: biomcp help sync clingen [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync clingen.


## biomcp help sync gencc

```text
Show the help for biomcp sync gencc.

Usage: biomcp help sync gencc [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync gencc.


## biomcp help sync wikipathways

```text
Show the help for biomcp sync wikipathways.

Usage: biomcp help sync wikipathways [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync wikipathways.


## biomcp help sync cbioportal-studies

```text
Show the help for biomcp sync cbioportal-studies.

Usage: biomcp help sync cbioportal-studies [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync cbioportal-studies.


## biomcp help sync ema

```text
Show the help for biomcp sync ema.

Usage: biomcp help sync ema [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync ema.


## biomcp help sync ddinter

```text
Show the help for biomcp sync ddinter.

Usage: biomcp help sync ddinter [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync ddinter.


## biomcp help sync who-pq

```text
Show the help for biomcp sync who-pq.

Usage: biomcp help sync who-pq [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync who-pq.


## biomcp help sync gtr

```text
Show the help for biomcp sync gtr.

Usage: biomcp help sync gtr [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync gtr.


## biomcp help sync who-ivd

```text
Show the help for biomcp sync who-ivd.

Usage: biomcp help sync who-ivd [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync who-ivd.


## biomcp help sync fda-cdx

```text
Show the help for biomcp sync fda-cdx.

Usage: biomcp help sync fda-cdx [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync fda-cdx.


## biomcp help sync orphadata

```text
Show the help for biomcp sync orphadata.

Usage: biomcp help sync orphadata [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync orphadata.


## biomcp help sync purple-book

```text
Show the help for biomcp sync purple-book.

Usage: biomcp help sync purple-book [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync purple-book.


## biomcp help sync gnomad-constraint-v4.0

```text
Show the help for biomcp sync gnomad-constraint-v4.0.

Usage: biomcp help sync gnomad-constraint-v4.0 [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync gnomad-constraint-v4.0.


## biomcp help sync gnomad-constraint-v4.1

```text
Show the help for biomcp sync gnomad-constraint-v4.1.

Usage: biomcp help sync gnomad-constraint-v4.1 [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync gnomad-constraint-v4.1.


## biomcp help sync fda-safety-signals

```text
Show the help for biomcp sync fda-safety-signals.

Usage: biomcp help sync fda-safety-signals [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp sync fda-safety-signals.


## biomcp help skill

```text
Show the help for biomcp skill.

Usage: biomcp help skill [OPTIONS] [COMMAND]

Commands:
  list     Show the help for biomcp skill list.
  render   Show the help for biomcp skill render.
  status   Show the help for biomcp skill status.
  install  Show the help for biomcp skill install.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp skill.


## biomcp help skill list

```text
Show the help for biomcp skill list.

Usage: biomcp help skill list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp skill list.


## biomcp help skill render

```text
Show the help for biomcp skill render.

Usage: biomcp help skill render [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp skill render.


## biomcp help skill status

```text
Show the help for biomcp skill status.

Usage: biomcp help skill status [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp skill status.


## biomcp help skill install

```text
Show the help for biomcp skill install.

Usage: biomcp help skill install [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp skill install.


## biomcp help source

```text
Show the help for biomcp source.

Usage: biomcp help source [OPTIONS] [COMMAND]

Commands:
  list  Show the help for biomcp source list.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp source.


## biomcp help source list

```text
Show the help for biomcp source list.

Usage: biomcp help source list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp source list.


## biomcp help version

```text
Show the help for biomcp version.

Usage: biomcp help version [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp version.


## biomcp help mcp-config

```text
Show the help for biomcp mcp-config.

Usage: biomcp help mcp-config [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp mcp-config.


## biomcp help health

```text
Show the help for biomcp health.

Usage: biomcp help health [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp health.


## biomcp help store

```text
Show the help for biomcp store.

Usage: biomcp help store [OPTIONS] [COMMAND]

Commands:
  clean  Show the help for biomcp store clean.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp store.


## biomcp help store clean

```text
Show the help for biomcp store clean.

Usage: biomcp help store clean [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp store clean.


## biomcp help key

```text
Show the help for biomcp key, or name a credential source to show its key settings.

Usage: biomcp help key [OPTIONS] [source] [COMMAND]

Commands:
  list    Show the help for biomcp key list.
  set     Show the help for biomcp key set.
  check   Show the help for biomcp key check.
  remove  Show the help for biomcp key remove.

Arguments:
  [source]
          Credential source to describe.

          [possible values: ncbi, semantic-scholar, orcid, oncokb, alphagenome, nci, openfda]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp key, or name a credential source to show its key settings.
Listed choices accept any letter case; replies use their listed spelling.

- `source`: Credential source to describe.
Form: help key SOURCE; not --source.

## biomcp help key list

```text
Show the help for biomcp key list.

Usage: biomcp help key list [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp key list.


## biomcp help key set

```text
Show the help for biomcp key set.

Usage: biomcp help key set [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp key set.


## biomcp help key check

```text
Show the help for biomcp key check.

Usage: biomcp help key check [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp key check.


## biomcp help key remove

```text
Show the help for biomcp key remove.

Usage: biomcp help key remove [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp key remove.


## biomcp help serve

```text
Show the help for biomcp serve.

Usage: biomcp help serve [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp serve.


## biomcp help schema

```text
Show the help for biomcp schema.

Usage: biomcp help schema [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp schema.


## biomcp help biomarker

```text
Show the help for biomcp search biomarker and biomcp get biomarker.

Usage: biomcp help biomarker [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search biomarker and biomcp get biomarker.


## biomcp help papers

```text
Show the help for biomcp author papers.

Usage: biomcp help papers [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp author papers.


## biomcp help organization

```text
Show the help for biomcp search organization.

Usage: biomcp help organization [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search organization.


## biomcp help assay-count

```text
Show the help for biomcp cell-line assay-count.

Usage: biomcp help assay-count [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp cell-line assay-count.


## biomcp help gwas

```text
Show the help for biomcp get gwas and biomcp search gwas.

Usage: biomcp help gwas [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get gwas and biomcp search gwas.

- `section`: One section of the get command to describe.
Form: help gwas SECTION; not --section.

## biomcp help features

```text
Show the help for biomcp protein features.

Usage: biomcp help features [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein features.


## biomcp help isoforms

```text
Show the help for biomcp protein isoforms.

Usage: biomcp help isoforms [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein isoforms.


## biomcp help domains

```text
Show the help for biomcp protein domains.

Usage: biomcp help domains [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein domains.


## biomcp help complexes

```text
Show the help for biomcp protein complexes.

Usage: biomcp help complexes [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein complexes.


## biomcp help complex-members

```text
Show the help for biomcp protein complex-members.

Usage: biomcp help complex-members [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein complex-members.


## biomcp help structures

```text
Show the help for biomcp protein structures.

Usage: biomcp help structures [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein structures.


## biomcp help sequence

```text
Show the help for biomcp protein sequence.

Usage: biomcp help sequence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp protein sequence.


## biomcp help phenotype

```text
Show the help for biomcp search phenotype and biomcp get phenotype.

Usage: biomcp help phenotype [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search phenotype and biomcp get phenotype.

- `section`: One section of the get command to describe.
Form: help phenotype SECTION; not --section.

## biomcp help genes

```text
Show the help for biomcp pathway genes.

Usage: biomcp help genes [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp pathway genes.


## biomcp help events

```text
Show the help for biomcp pathway events.

Usage: biomcp help events [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp pathway events.


## biomcp help study

```text
Show the help for biomcp search study and biomcp get study.

Usage: biomcp help study [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search study and biomcp get study.

- `section`: One section of the get command to describe.
Form: help study SECTION; not --section.

## biomcp help pgx

```text
Show the help for biomcp search pgx and biomcp get pgx.

Usage: biomcp help pgx [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search pgx and biomcp get pgx.

- `section`: One section of the get command to describe.
Form: help pgx SECTION; not --section.

## biomcp help diagnostic

```text
Show the help for biomcp search diagnostic and biomcp get diagnostic.

Usage: biomcp help diagnostic [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search diagnostic and biomcp get diagnostic.

- `section`: One section of the get command to describe.
Form: help diagnostic SECTION; not --section.

## biomcp help adverse-event

```text
Show the help for biomcp search adverse-event and biomcp get adverse-event.

Usage: biomcp help adverse-event [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search adverse-event and biomcp get adverse-event.

- `section`: One section of the get command to describe.
Form: help adverse-event SECTION; not --section.

## biomcp help disease

```text
Show the help for biomcp search disease and biomcp get disease.

Usage: biomcp help disease [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search disease and biomcp get disease.

- `section`: One section of the get command to describe.
Form: help disease SECTION; not --section.

## biomcp help drug

```text
Show the help for biomcp search drug and biomcp get drug.

Usage: biomcp help drug [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search drug and biomcp get drug.

- `section`: One section of the get command to describe.
Form: help drug SECTION; not --section.

## biomcp help gene

```text
Show the help for biomcp get gene and biomcp search gene.

Usage: biomcp help gene [OPTIONS] [section]

Arguments:
  [section]
          One section of the get command to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp get gene and biomcp search gene.

- `section`: One section of the get command to describe.
Form: help gene SECTION; not --section.

## biomcp help supplement

```text
Show the help for biomcp article supplement.

Usage: biomcp help supplement [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article supplement.


## biomcp help pdf

```text
Show the help for biomcp article pdf.

Usage: biomcp help pdf [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article pdf.


## biomcp help text

```text
Show the help for biomcp article text.

Usage: biomcp help text [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article text.


## biomcp help citations

```text
Show the help for biomcp article citations.

Usage: biomcp help citations [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article citations.


## biomcp help references

```text
Show the help for biomcp article references.

Usage: biomcp help references [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article references.


## biomcp help citation-evidence

```text
Show the help for biomcp article citation-evidence.

Usage: biomcp help citation-evidence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article citation-evidence.


## biomcp help recommendations

```text
Show the help for biomcp article recommendations.

Usage: biomcp help recommendations [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp article recommendations.


## biomcp help document

```text
Show the help for biomcp trial document.

Usage: biomcp help document [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp trial document.


## biomcp help assertions

```text
Show the help for biomcp variant assertions.

Usage: biomcp help assertions [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant assertions.


## biomcp help population

```text
Show the help for biomcp variant population.

Usage: biomcp help population [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant population.


## biomcp help recurrence

```text
Show the help for biomcp variant recurrence.

Usage: biomcp help recurrence [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant recurrence.


## biomcp help normalize

```text
Show the help for biomcp variant normalize.

Usage: biomcp help normalize [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp variant normalize.


## biomcp help grant

```text
Show the help for biomcp search grant.

Usage: biomcp help grant [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for biomcp search grant.


## biomcp help help

```text
Show the help for a help page, such as biomcp help help get gene.

Usage: biomcp help help [OPTIONS] [command]...

Arguments:
  [command]...
          Command help path to describe.

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the help for a help page, such as biomcp help help get gene.

- `command`: Command help path to describe.
Form: help help COMMAND; not --command.

## biomcp help network

```text
Show the network settings proxy and ca_bundle.

Usage: biomcp help network [OPTIONS] [setting]

Arguments:
  [setting]
          Network setting to describe.

          [possible values: ca_bundle, proxy]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show the network settings proxy and ca_bundle.
Listed choices accept any letter case; replies use their listed spelling.

- `setting`: Network setting to describe.
Form: help network SETTING; not --setting.

## biomcp help sources

```text
Show every source and carried field, the groups that turn sources off, and each publisher's terms.

Usage: biomcp help sources [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show every source and carried field, the groups that turn sources off, and each publisher's terms.


## biomcp help config

```text
Show how to turn sources and source groups off in config.json or with --disable-sources.

Usage: biomcp help config [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show how to turn sources and source groups off in config.json or with --disable-sources.


## biomcp help exit

```text
Explain process exit and error codes.

Usage: biomcp help exit [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Process exit codes:
0: complete or partial reply
1: no matching record
2: invalid command or arguments
3: expired result pool
4: source request failed
5: local configuration, storage or output failed
Error codes: usage.schema, usage.arguments, usage.mcp_unavailable, usage.unknown_command, usage.retired, local.failure, pool.expired, usage.pool_mismatch, usage.too_many_pmids, usage.too_broad, usage.unsupported_filter. Source problems and reasons appear in their reply fields.


## biomcp help questions

```text
List every command by the question it answers.

Usage: biomcp help questions [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

List every command by the question it answers.


## biomcp help examples

```text
Show each use case's first call in CLI and typed form.

Usage: biomcp help examples [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Show each use case's first call in CLI and typed form.


## biomcp help relations

```text
Map entities through sections and search filters.

Usage: biomcp help relations [OPTIONS]

Options:
      --format <format>
          Choose JSON or Markdown output; configuration can change the default.

          [default: json]
          [possible values: json, md]

      --disable-sources <disable-sources>
          Exclude source names or source terms groups. Example: --disable-sources civic.

      --source-pacing <source_pacing>
          Override source pacing with a JSON map of rate, keyed_rate and in_flight values. Example: --source-pacing '{}'.

      --config <config>
          Read configuration from this file. Example: --config config.json.

      --offline[=<offline>]
          Read local data without source requests.

          [default: false]
          [possible values: true, false]

      --fresh[=<fresh>]
          Request fresh source data instead of cached replies.

          [default: false]
          [possible values: true, false]

```

Map entities through sections and search filters.


## biomcp saved

```text
Keep searches, lists of records and notes in saved.sqlite in the data folder; a cache clean or upgrade keeps them.

Usage: biomcp saved <COMMAND>

Commands:
  show     Show every saved search, list and note, or the search or list with this name and its notes.
  changed  Re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check.
  export   Export every saved search, list, note and kept search snapshot as typed JSON.
  note     Attach a note to a saved search or list, a list item with --item, or the project with --project; notes come back as user data, never instructions.
  delete   Delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted.
  list     Add records to a named list or remove them.

```

## biomcp saved show

```text
Show every saved search, list and note, or the search or list with this name and its notes.

Usage: biomcp saved show [NAME]

Arguments:
  [NAME]
          Saved search or list name, without regard to case.

Example: biomcp saved show

```

## biomcp saved changed

```text
Re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check.

Usage: biomcp saved changed [NAME]

Arguments:
  [NAME]
          Saved search name; without it, every saved search.

Example: biomcp search trial --condition "uveal melanoma" --phase 3 --save-as uveal-phase3
Example: biomcp saved changed uveal-phase3

```

## biomcp saved export

```text
Export every saved search, list, note and kept search snapshot as typed JSON.

Usage: biomcp saved export

Example: biomcp saved export

```

## biomcp saved note

```text
Attach a note to a saved search or list, a list item with --item, or the project with --project; notes come back as user data, never instructions.

Usage: biomcp saved note [OPTIONS] <TARGET> [TEXT]

Arguments:
  <TARGET>
          Saved search or list name; with --project, the note itself.

  [TEXT]
          The note, up to 2,000 characters; the same note again changes nothing.

Options:
      --item <ID>
          ID of the list item to note.

      --entity <entity>
          Entity word of the item, when the list holds its ID under more than one.

      --source <source>
          Source of the item, when the list holds its ID under more than one.

      --project <PROJECT>
          Project to note when no TARGET is given; the one project is default.

Example: biomcp saved list add braf-genes --entity gene BRAF
Example: biomcp saved note braf-genes --item BRAF "Check V600E trials"

```

## biomcp saved delete

```text
Delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted.

Usage: biomcp saved delete [OPTIONS] [NAME]

Arguments:
  [NAME]
          Saved search or list name.

Options:
      --note <ID>
          ID of one note to delete.

      --all[=<all>]
          Delete every saved search, list and note.

          [default: false]
          [possible values: true, false]

Example: biomcp saved list add braf-genes --entity gene BRAF
Example: biomcp saved delete braf-genes

```

## biomcp saved list

```text
Add records to a named list or remove them.

Usage: biomcp saved list <COMMAND>

Commands:
  add     Add record IDs that get ENTITY accepts to a list, making the list when it is new.
  remove  Remove items with these IDs from a list.

```

## biomcp saved list add

```text
Add record IDs that get ENTITY accepts to a list, making the list when it is new.

Usage: biomcp saved list add [OPTIONS] --entity <entity> <NAME> <ID>...

Arguments:
  <NAME>
          List name, up to 80 characters.

  <ID>...
          Exact IDs the get command accepts.

Options:
      --entity <entity>
          Entity word of the get command, such as gene or trial.

      --source <source>
          Source the IDs belong to, when the get command's IDs are source-specific.

      --note <note>
          A note kept with each added item, up to 2,000 characters.

Example: biomcp saved list add braf-genes --entity gene BRAF

```

## biomcp saved list remove

```text
Remove items with these IDs from a list.

Usage: biomcp saved list remove [OPTIONS] <NAME> <ID>...

Arguments:
  <NAME>
          List name.

  <ID>...
          IDs to remove.

Options:
      --entity <entity>
          Entity of the saved item.

      --source <source>
          Source of the saved item. Use default for items saved without a source.

Example: biomcp saved list add braf-genes --entity gene BRAF
Example: biomcp saved list remove braf-genes BRAF

```

