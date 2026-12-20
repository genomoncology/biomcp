# Upgrade from BioMCP 0.9 to 1.0

Upgrade through the package manager or verified installer that installed 0.9. For uv, run `uv tool upgrade biomcp-cli`, then run `biomcp version` to confirm the installed version. The package name `biomcp-cli` and the executable name `biomcp` stay the same.

To remove a standalone install, delete only the executable you installed. The installer defaults to `$HOME/.local/bin/biomcp` (`biomcp.exe` on Windows). For a custom install, remove it from the directory you passed as `INSTALL_DIR` or set in `BIOMCP_INSTALL_DIR`.

## Move from biomcp-python 0.7.3

The Python library ended with 0.7.3. If your code imports `biomcp`, keep `biomcp-python==0.7.3` in a separate environment or migrate to the CLI or MCP. The 1.0 package installs the matching version of `biomcp-cli`, which supplies the native executable. The old library receives no further updates.

In your client’s environment, run `python -m pip install --upgrade biomcp-python` or `uv pip install --upgrade biomcp-python`. Check with `biomcp version`. The package provides a small launcher that passes arguments to the adjacent `biomcp-cli` executable. If you remove `biomcp-python`, use `biomcp-cli` directly or reinstall `biomcp-cli` to restore the short command. Remove both packages for a clean uninstall.

Stdio clients can keep `uv run --with biomcp-python biomcp run`, `biomcp run` or `biomcp run --mode stdio`. Each starts `biomcp serve`. Refresh the tool list after upgrading. For `--mode worker` or `--mode streamable_http`, change the server command to `biomcp serve --http 127.0.0.1:8000` and connect with Streamable HTTP at `http://127.0.0.1:8000/mcp`. Replace the IP and port together. Legacy SSE at `/sse` is unavailable. See [HTTP listener settings](configuration.md#http-listener) before binding outside loopback.

Use `biomcp search article TEXT` for `biomcp article search -k TEXT`. The CLI accepts either word order when the command and options still exist. For old openFDA commands, use `search` or `get` with `adverse-event` (sources `faers` and `maude`) or `drug` (sources `openfda-label`, `drugsfda` and `fda-drug-recall`). There is no shortage lookup. Find trials by intervention with `search trial --intervention NAME`.

## Update scripts and MCP clients

JSON is now the default CLI output. For Markdown, add `--format md` to the command or set `"format": "md"` in configuration. MCP wraps replies in JSON. The research `fetch` tool can carry record text formatted as Markdown. Scripts should read the advertised schema, get records from `result`, check `status` and `sources`, and pass a returned `next[].args` array as separate arguments. See the [output migration](../release/notes.md#output-migration) for the old-to-new field map.

Run `biomcp mcp-config` and update your MCP client with the result. Stdio clients still start `biomcp serve`. The server lists two tools: `search_tools` finds a tool and loads its inputs, and `call_tool` runs it. For example, call `call_tool` with `{"name":"gene","arguments":{"action":"get","get":{"id":"KRAS"}}}` for a KRAS lookup.

To keep the `biomcp` tool that takes CLI-style arguments, with `search` and `fetch`, change the client's arguments from `["serve"]` to `["serve", "--tool-mode", "single"]` or set `"mcp_tool_mode": "single"` in configuration. To list one tool per entity, use `["serve", "--catalog", "full"]` or `"mcp_catalog": "full"`, and follow the [old tool name map](../release/notes.md#typed-tool-names-for-0x-and-hosted-users). For HTTP, migrate to `biomcp serve --http [ADDR]` and use the `/mcp` endpoint. See [hosted server configuration](configuration.md#hosted-servers) for access and source settings.

## Commands

Add `biomcp` before the commands below. Replace placeholders such as `ID` and `TEXT` with your values, and quote values containing spaces. Follow the returned page command when one is available. Some page commands contain `--pool`, an ID for a stored search result used to continue the same search, or `--next-page`, a continuation token. Keep the returned arguments and source settings together.

The [command reference](reference/commands.md) lists the accepted arguments and sections. “Unavailable” means there is no equivalent BioMCP command in 1.0.

### Setup and maintenance

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `COMMAND -j` or `COMMAND --json` | `COMMAND --format json` | One option selects the output format. JSON is the default. |
| `COMMAND --no-cache` | `COMMAND --fresh` | Requests a fresh source read under the 1.0 store rules. |
| `cache clean` | `store clean` | Clears expired replies and stored result collections. The `--dry-run`, `--max-age` and `--max-size` policies are gone. |
| `cache clear`, `cache path`, `cache stats` | Unavailable | Use `store clean` for expired data and see [cache and store folders](configuration.md#cache-and-store-folders) for the paths. Full wipe and statistics commands were removed. |
| `serve-http` | `serve --http ADDR --allow-host HOST` | Combines host and port in `ADDR`. Repeat `--allow-host` for a non-loopback listener. `--unsafe-allow-any-host` was removed. |
| `gencc sync` | `sync gencc` | Installs the complete GenCC bundle. Read submissions with `get gene SYMBOL gencc`. |
| `gtr sync` | `sync gtr` | Installs both GTR files as one dataset. |
| `who-ivd sync` | `sync who-ivd` | Installs the complete WHO diagnostic export. |
| `ema sync` | `sync ema` | Installs the complete EMA medicines file. |
| `who sync` | `sync who-pq` | Installs the WHO finished-product export. |
| `ddinter sync` | `sync ddinter` | Installs all DDInter files together and retains the last usable copy on failure. |
| `cvx sync` | Unavailable | CVX lookup was removed. VAERS summaries report vaccine categories as published by the source. |
| `list` | `help`, `help ENTITY`, `help search ENTITY` or `help get ENTITY` | Help describes a particular command or entity. |
| `discover`, `search all` | Unavailable. Start with `search ENTITY`. | Choose the entity and source explicitly. Automatic routing, blended rankings and cross-entity counts were removed. |
| `health` with `--api`, `health --apis-only`, `health --fail-on-error` | `health` | Health checks the current source registry under your source settings. Read the reported outcomes instead of relying on the old selectors or failure flag. |
| `mcp tools` | MCP `tools/list` or CLI `help` | The server lists the tools enabled for the client. CLI help describes the command grammar. |
| `mcp-config` with `--absolute-path` | `mcp-config` | The executable path is always absolute. Keep `--client CLIENT` if needed. |
| `version`, `version --verbose` | `version` or `version --verbose` | The verbose reply includes the commit, build target, configuration path and cache path. Use `schema` for schema details. |
| `skill install` | `skill install DIR` | Use `skill install DIR --force` to refresh a managed copy. |
| `skill list` | `skill list` | List the worked examples embedded in the executable. |
| `skill render` | `skill render` | Print the skill as Markdown. |
| `skill status` | `skill status DIR` | Check the installed skill in DIR. |
| `update`, `uninstall` | Your package manager or installer | For uv, use `uv tool upgrade biomcp-cli` or `uv tool uninstall biomcp-cli`. For a standalone executable, use the removal steps above. |

### Articles and authors

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `search article` | `search article TEXT` | Use positional text in place of `--keyword`. The `--query` alias still works. Use `--since` / `--until` for date bounds. PubMed is the default. Use `--sort` for a supported source order. Ranking weights, source caps, sessions, debug plans and `--full` were removed. |
| `get article` | `get article ID [SECTION...]`, `article text ID`, `article pdf ID --save PATH` or `article supplement ID FILE` | `fulltext` gives the outline and `article text ID --part N` replaces line ranges. `pdf` gives link and license information. `supplements` lists files by exact name. Use `--save PATH` on the reader in place of `--output` or `--out`. The old asset view and paging flags were removed. |
| `article authors` | `get article ID` or `get article ID indexing` | The card carries authors. Indexing adds affiliation and ORCID data. |
| `article entities` | `get article ID annotations` | Annotations have one bounded shape, without the old `--limit` and `--full` modes. |
| `article batch` | `get article ID1 ID2 ...` | One command returns cards in input order. |
| `article citations` | `article citations ID --source semantic-scholar` | Keeps Semantic Scholar citation contexts and intents. iCite is now the default. |
| `article references` | `article references ID --source semantic-scholar` | Keeps Semantic Scholar reference contexts and intents. iCite is now the default. |
| `article citation-evidence` | `article citation-evidence CITING CITED [--fulltext]` | Reads evidence for a specific pair, with source paragraphs on request. |
| `article supplement-search` | `article supplement ID FILE --find TEXT` | An exact filename replaces `--asset`. Get filenames with `get article ID supplements`. |
| `article recommendations` | `article recommendations ID [--negative ID]` | Keeps a source-native list from Semantic Scholar. |
| `variant articles` | `search article --gene SYMBOL --variant CHANGE` | Explicit filters replace input files, hidden strategies, verification scores and confirmed-only filtering. |
| `gene articles` | `search article --gene SYMBOL` | Gene-filtered results use article search paging. |
| `disease articles` | `search article --disease TEXT` | The disease filter uses the selected article source. |
| `drug articles` | `search article --drug TEXT` | The drug filter selects a source search. See [drug-name lookups](cautions.md#partial-replies-and-drug-name-lookups). |
| `search author` | `search author TEXT` | Positional text replaces `-q` / `--query`. Search returns the publisher's own ordering. |
| `get author` | `get author semantic-scholar:ID` or `get author orcid:ID` | Use provider-qualified IDs. Replace the old `semanticscholar:` spelling. Results retain distinct source identities. |
| `author papers` | `author papers PROVIDER:ID` | Uses the exact author ID. Semantic Scholar `--full` selects the same rich page as the details section. |

### Clinical trials and adverse events

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `search trial` | `search trial TEXT` or `search trial --variant CHANGE` | Use `--variant` for legacy `--mutation` and free-text `--biomarker`. For coded NCI biomarker filters, use `--biomarker-code`. Use `--criteria` for literal eligibility text and `--updated-since` / `--updated-until` for registry update dates. Therapy-line filters were removed. `--exact-term` skips name and spelling expansion. |
| `get trial` | `get trial NCT [SECTION...]` | Returns the card and individually paged sections. Replace the old `get trial NCT document` route with `get trial NCT documents` for the file list and `trial document NCT FILE --save PATH` to save one exact file at the CLI. |
| `batch` | `get ENTITY ID1 ID2 ... [SECTION...]` | For example, replace `batch trial` with `get trial NCT1 NCT2` and `batch article` with `get article ID1 ID2`. Use trailing section names instead of `--sections`. `--mode` was removed. For PDFs, use the article PDF section and explicit save command. |
| `gene trials` | `search trial --gene SYMBOL` | Gene discovery uses the registry's text fields. Follow the returned page command. |
| `variant trials` | `search trial --gene SYMBOL --variant CHANGE` | Protein spellings can widen a source search. Discovery does not determine eligibility. |
| `disease trials` | `search trial --condition TEXT` | The registry searches the supplied condition. The NCI source uses condition codes. |
| `drug trials` | `search trial --intervention NAME` | Uses the registry intervention field. `--exact-term` replaces `--no-alias-expand`. |
| `search adverse-event` | `search adverse-event TEXT` or `search adverse-event TEXT --source maude` | Choose FAERS for drug reports and MAUDE for device reports. FAERS supports repeated exact `--drug` fields, `--received-from` / `--received-to` and `--serious VALUE`; bare `--serious` now needs `any`. The outcome, suspect-only, demographic, reporter, count and classification filters were removed. For a recall instead of a report, use `search drug --source fda-drug-recall` or `search diagnostic --source fda-device-recall`. |
| `get adverse-event` | `get adverse-event ID --source SOURCE [SECTION]` | Use the native report ID and a source-specific section. Unbounded `all`, guidance and historical report versions are unavailable. |
| `drug adverse-events` | `search adverse-event NAME` | Reads reports directly. The old trial fallback was removed. |

### Genes, variants, phenotypes and pathways

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `search gene` | `search gene TEXT --locus-group GROUP --band BAND` | Use positional text, `--locus-group` for `--type` and `--band` for a cytogenetic band such as `7q34`. The bare chromosome filter `--chromosome` was removed. The pathway and GO filters and the gene-row region filter were removed. In 1.0, `--region` returns overlapping ClinGen dosage regions for a GRCh38 interval. |
| `get gene` | `get gene SYMBOL [SECTION...]` | The card uses HGNC identity. Use `expression` for Human Protein Atlas data, formerly `hpa`. GTEx, the DisGeNET section and locally computed enrichment were removed. See the command reference for available sections. |
| `gene definition`, `gene get`, `gene SYMBOL` | `get gene SYMBOL` | The source card carries the gene definition. |
| `gene drugs` | Unavailable | Reverse gene-to-drug lookup was removed. Use `get drug ID SECTION` to inspect a known drug's source records. |
| `gene pathways` | `get gene SYMBOL pathways` or `search pathway --gene SYMBOL` | The section gives a short list. Use search for membership paging. |
| `gene cell-lines` | Unavailable | There is no verified join from the expression records to cell-line IDs. |
| `search variant` | `search variant --gene SYMBOL --protein CHANGE` or `search variant --region REGION --build BUILD` | `--protein` replaces `--hgvsp`. Use `--query` for gene/protein shorthand, or for raw MyVariant text with explicit `--source myvariant`. The command reference lists supported filters. The old score and frequency filters are unavailable. |
| `get variant` | `get variant ID [SECTION...] --build BUILD` | `--build` replaces `--assembly` and is required for chromosome notation. Search gene and protein shorthand first. Use `predict` for `predictions`, `variant population ID --detail` for `population-details` and `variant recurrence ID --source cbioportal` with explicit gene, study, profile and sample set for the old cBioPortal section. |
| `variant oncokb` | `get variant ID oncokb --build BUILD --tumor-type TEXT` | Uses the caller's OncoKB key and explicit build and tumor type. |
| `variant erepo` | `variant assertions CAID --source erepo` | The CAid is positional. Use `--assertion ID` and optional `--version` for detail. The gene-wide option was removed. |
| `variant normalize` | `variant normalize --source SERVICE --hgvs TEXT` | Replaces the positional service and `--input`. Select CAR, Mutalyzer, VariantValidator or `all`. VariantValidator and `all` require `--build`. The services report independently. |
| `variant structure` | Unavailable | `get gene SYMBOL protein` can identify linked protein records. There is no variant-to-structure mapping. |
| `gene cspec document`, `variant cspec` | Unavailable | The ClinGen CSpec document reader is unavailable in 1.0. |
| `search gwas` | `search gwas --gene SYMBOL` or `search gwas --trait TEXT` | Uses the GWAS Catalog's mapped gene or trait selectors. A p-value threshold uses the source's ascending p-value order. |
| `search phenotype` | `search phenotype TEXT` | Discovery uses literal Monarch term search. Source-listed associations are separate from phenotype term ranking. |
| `search pathway` | `search pathway TEXT`, `search pathway --gene SYMBOL` or `search pathway --top-level` | Positional text replaces `--query`. Gene and top-level selectors are explicit. The old type filter was removed. |
| `get pathway` | `get pathway ID [SECTION]` | Supply a human Reactome or WikiPathways ID and select a section supported by that source. |
| `pathway drugs` | Unavailable | Whole-pathway and reverse gene-to-drug lookup were removed. |
| `pathway articles` | `search article TEXT` | Supply the article search words directly in place of automatic title matching. |
| `pathway trials` | `search trial --gene SYMBOL` | Select a pathway member to search. Automatic condition matching and first-gene selection were removed. |
| `enrich` | Unavailable | 1.0 retrieves pathway records. It has no enrichment calculation. |
| `search protein` | `search protein TEXT` or `search protein --gene SYMBOL` | Uses positional text and reviewed human scope. The all-species option was removed. Follow returned `--pool` and `--offset` arguments in place of `--next-page`. |
| `get protein` | `get protein ID [--section SECTION]` | Use a UniProt accession or a gene symbol, which HGNC resolves to the same record, and select a named section. |
| `protein structures` | `protein structures ID` | Returns source-listed PDB references with bounded paging and no inferred variant placement. |

### Drugs, diseases, diagnostics and cell lines

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `search drug` | `search drug TEXT --source SOURCE` | Positional text replaces `--query`. Select the publisher and its supported fields. The old region and product-type filters and broad mechanism and interaction discovery were removed. Some sources offer explicit indication or mechanism-of-action fields. |
| `get drug` | `get drug ID [SECTION] --source SOURCE` | Select the source record through search. Source choice replaces region-based selection. For `--raw` or the old `safety` section, use `get drug ID label --source openfda-label --label-section HEADING`. |
| `drug interactions` | `get drug ID interactions --source ddinter` | Use `--section-limit` and `--section-offset` for the stored interaction pairs. |
| `drug cell-lines` | Unavailable | Local drug and cell-line screening was removed. |
| `search disease` | `search disease TEXT` or `search disease --source hpo --phenotype HP:ID` | Use literal ontology text or an exact phenotype ID. The inheritance, onset and fallback flags were removed. |
| `get disease` | `get disease ID [SECTION]` | Use a source-qualified ID. Find it with disease search, which replaces `--name` on get. |
| `disease drugs` | Unavailable | The convenience indication search was removed. Supported drug sources may provide native indication filters. |
| `search diagnostic` | `search diagnostic --source SOURCE` | Pick the source first. For a GTR condition use `--condition-id` in place of the old disease filter. Source-specific rows replace `--full`. |
| `get diagnostic` | `get diagnostic ID --source SOURCE [SECTION]` | Select an exact native ID and a section supported by the source. Automatic regulatory overlays and `all` were removed. |
| `search pgx` | `search pgx --source cpic --gene SYMBOL` or `search pgx --source clinpgx --variant RSID` | CPIC returns gene/drug pairs and ClinPGx returns clinical annotations. Use the `clinpgx` source name in place of `pharmgkb`. The old evidence and testing filters are unavailable. |
| `get pgx` | `get pgx --source cpic --gene SYMBOL [SECTION]` | Choose one section in place of `--full`. Use `--section-limit` and `--section-offset` for its rows. |
| `search cell-line` | `search cell-line TEXT` | Positional text replaces `-q` / `--query`. Source spellings and order are preserved. |
| `get cell-line` | `get cell-line ACCESSION [SECTION]` | Use an exact accession. The drug-response section is unavailable. |
| `cell-line drug-response` | Unavailable | PharmacoDB drug-response data requires affirmative reuse terms. |

### Studies and charts

| 0.9 command | 1.0 command | Why it changed |
| --- | --- | --- |
| `study list` | `search study` | Searches the source's public catalog instead of listing local installs. |
| `study download` | `sync cbioportal-studies` and `get study ID files` | Synchronize metadata and read exact source file references. Whole-study downloads and `--list` were removed. |
| `study query`, `study top-mutated`, `study filter`, `study cohort`, `study survival`, `study compare`, `study co-occurrence` | Unavailable. Use `get study ID` for metadata. | Use the publisher's study page for analysis. BioMCP retrieves the study's source records. |
| `chart bar`, `chart box`, `chart density`, `chart heatmap`, `chart histogram`, `chart pie`, `chart ridgeline`, `chart scatter`, `chart stacked-bar`, `chart survival`, `chart violin`, `chart waterfall` | Unavailable | Chart generation was removed. Use the appropriate entity command for source data. |

## Configuration and keys

Create a new [JSON configuration file](configuration.md#local-source-exclusions) at `$XDG_CONFIG_HOME/biomcp/config.json` or `~/.config/biomcp/config.json` on Unix, or `%APPDATA%/biomcp/config.json` on Windows. Use the [configuration keys](configuration.md#configuration-keys) for the new file. For old cache settings, source exclusions, build defaults and other environment variables, see the [configuration migration](../release/notes.md#configuration-migration).

Run `biomcp key set SOURCE` to enter a key at a prompt that hides its value. Stored keys take precedence over provider environment variables. See [API keys](configuration.md#api-keys) and [network trust and proxies](configuration.md#network-trust-and-proxies) for setup. Before commercial use, review the current publisher terms and [configure source exclusions](configuration.md#local-source-exclusions).
