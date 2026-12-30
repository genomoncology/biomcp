# MCP tool reference

[Server configuration](../configuration.md) covers keys, HTTP and source settings.

## Tool modes

BioMCP rejects JSON-RPC batches with `{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"Invalid Request"}}`, including batches sent under [MCP 2025-03-26, which allows clients to send batches](https://modelcontextprotocol.io/specification/2025-03-26/basic#batching).

`biomcp serve` lists two compact tools by default, `search_tools` and `call_tool`. They reach every typed tool while keeping the list a client loads small. Two options choose another list:

- `biomcp serve --catalog full` lists every typed tool with its inputs.
- `biomcp serve --tool-mode single` lists the `biomcp` tool, which takes CLI-style arguments, with the research `search` and `fetch` tools. Choose it for a client that needs `search` and `fetch` in its tool list, or for prompts written for the `biomcp` tool.

In configuration, set `"mcp_catalog": "full"` or `"mcp_tool_mode": "single"`. A flag overrides its setting, and the catalog applies only to typed mode, which is the default.

### Compact tools

1. Call `search_tools` with `{"query":"trials near a city"}` for up to five names and short descriptions.
2. Call `search_tools` with `{"name":"trial"}` to load that tool's definition. Each call loads one definition, so a reply stays small enough for clients that cut long replies. Make parallel calls for several tools. If you know the name, skip step 1. The `tools` array is empty when nothing matches.
3. Call `call_tool` with `{"name":"trial","arguments":{"action":"search","search":{"condition":"melanoma"}}}`. It returns the same reply and errors as a direct `trial` call. Use the same wrapper for suggested next calls.

Choose exactly one of `query` and `name`. Definitions include inputs, descriptions and annotations. Only `name` accepts `output_schema`. Omit it unless you need the reply schema.

Set `"mcp_compact_research_tools": true` in configuration to add `search` and `fetch` beside `search_tools` and `call_tool` (four tools instead of two). It is `false` by default and leaves full and single lists unchanged.

A client can also request the compact list from a full typed server by including `"biomcp/compactCatalog": true` in `tools/list` request metadata.

### Typed tools

The typed catalog has 18 tools: 13 entity tools, `biomcp`, `help`, `search`, `fetch` and `saved`. A server you run with `--hosted` offers `saved` only when started with `--saved-folder`. An entity tool takes `action` and one object named after the action, such as `gene` with `{"action":"get","get":{"id":"BRAF"}}`. That object is the command's own schema, so every filter, section and paging option is named and typed. Every search takes its text as `query`, every get takes its record ID as `id`, and sections go in `section`; an ID, a section or any list argument may be one string or a list. The advertised entity schemas accept only their named fields. The server still recognizes common aliases (`input`, `text`, `name`, `keyword`, `keywords`, `sections`) when a client sends them directly. Section words are plain text listed in each action's description rather than a fixed list in its schema, so a wrong one reaches the server, which answers with the call that works: article `text` names `fulltext`. A section sent as an action, such as `approvals` on `drug`, is answered with the `get` call that reads it. The same action name means the same command on every tool that carries it. `get` returns the first page of a record, and a facet action such as `features` or `text` returns all of it. Links between things are views on the tools for the things they link: `gwas` on gene, variant, disease and study, and `pgx_get` on gene and drug. Helpers sit on the tool whose filters use them: authors on `article`, organizations and biomarkers on `trial`.

An entity tool also answers a call that can mean only one thing, and says how it read it. The reply carries `read_as`, with the `name` and `arguments` of the call in its right form, so the next call can use that form. A call that was already right has no `read_as`.

| Sent | Read as |
| --- | --- |
| `trial` without an `action`, or with the search object or its options in another place | `trial` with `{"action":"search","search":{"condition":"melanoma"}}` |
| `drug` in a trial search | `intervention` |
| `symbol` in a gene `get` | `id` |
| The plural of an option that takes a list, such as `conditions` | `condition` |
| `id` in a `protein` action that takes an `accession` or an `isoform` | That option |
| `gene` in one of those actions, when it leads to one reviewed human accession | That accession |
| `Phase 3` or `Phase III` in a ClinicalTrials.gov search | `3` |
| A list of statuses in a ClinicalTrials.gov search | Either of them, as `query` text the registry reads as a filter |
| `city` in a ClinicalTrials.gov search | A site in that city, and in the `country` you name, as `query` text |
| A US `state` by name or code in a ClinicalTrials.gov search | One site in that state and in the United States, as `query` text |
| A GTR test ID in a diagnostic `get` without `source` | `gtr` |
| A name in `fields` that ends just one path of the rows, such as an article's `title` | `header.title` |

A call that worked without this is answered as before. A call that could mean two things is refused, and where each of them would run, `next` holds them all: an ID or limit given twice with different values, a gene with two reviewed proteins such as CDKN2A, or an ID that two actions take. A call is also refused when reading it would leave out something you sent. `open` as a status or a `state` is refused, because it could mean recruiting trials or a place. So is a `state` with another country.

An option sent as `null`, an empty text or an empty list counts as not sent when a call is read this way, so it never decides what a call means.

When no protein is found for a gene, or a source doesn't answer, the reply says so instead of answering something else. `not_read` holds the call that was not read and the `reason`, such as "No reviewed human protein was found for XIST, so protein features with position 45, limit 1 was not read."

For CPIC pair levels, call `gene` with `{"action":"pgx","pgx":{"source":"cpic","drug":"oxcarbazepine"}}`. Read `genesymbol` and `cpiclevel` in each row of `result.items`. To list pairs for one gene, replace `"drug":"oxcarbazepine"` with `"gene":"HLA-A"`. Recommendations and guidelines use `pgx_get` with a gene. If you give only a drug, the error's first `next` call lists its gene pairs. In compact mode, pass the step's `name` and `arguments` to `call_tool`.

| Tool | Reads | Actions | Example |
| --- | --- | --- | --- |
| `gene` | Genes, with pharmacogenomics and GWAS views | `search`, `get`, `pgx`, `pgx_get`, `gwas` | `{"action":"get","get":{"id":"BRAF"}}` |
| `variant` | Variants, with normalization, source assertions, population frequency, recurrence and GWAS views | `search`, `get`, `normalize`, `assertions`, `population`, `recurrence`, `gwas`, `gwas_get` | `{"action":"get","get":{"id":"rs113488022"}}` |
| `disease` | Diseases such as NCIT:C3224 (melanoma), with a GWAS view | `search`, `get`, `gwas` | `{"action":"get","get":{"id":"NCIT:C3224","source":"ols"}}` |
| `drug` | Drugs, with a pharmacogenomics view | `search`, `get`, `pgx_get` | `{"action":"get","get":{"id":"NDA021588","section":"approvals"}}` (Gleevec, imatinib) |
| `trial` | ClinicalTrials.gov trials, with organization and biomarker helpers | `search`, `get`, `document`, `organization_search`, `biomarker_search`, `biomarker_get` | `{"action":"search","search":{"condition":["melanoma"]}}` |
| `article` | Articles, with full text, PDFs, supplements, citation walks and author helpers | `search`, `get`, `text`, `pdf`, `supplement`, `citations`, `references`, `citation_evidence`, `recommendations`, `author_search`, `author_get`, `author_papers`, `grant_search` | `{"action":"search","search":{"query":"AKT1 E17K"}}` |
| `protein` | Proteins, with features, isoforms, domains, structures, sequence and complexes | `search`, `get`, `features`, `isoforms`, `domains`, `complexes`, `complex_members`, `structures`, `sequence` | `{"action":"get","get":{"id":"P04637"}}` |
| `pathway` | Pathways, with their genes and events | `search`, `get`, `genes`, `events` | `{"action":"search","search":{"query":"MAPK"}}` |
| `phenotype` | Phenotype terms | `search`, `get` | `{"action":"search","search":{"query":"seizure"}}` |
| `adverse_event` | Adverse event reports | `search`, `get` | `{"action":"search","search":{"drug":["imatinib"]}}` |
| `diagnostic` | Diagnostic tests and devices | `search`, `get` | `{"action":"search","search":{"gene":"BRCA1","source":"gtr"}}`. On a fresh store, run `biomcp sync gtr` first. |
| `cell_line` | Cell lines, with an assay count | `search`, `get`, `assays` | `{"action":"search","search":{"query":"A375"}}` |
| `study` | cBioPortal studies, and GWAS Catalog studies through the GWAS views | `search`, `get`, `gwas`, `gwas_get` | `{"action":"search","search":{"query":"melanoma"}}`. Run `biomcp sync cbioportal-studies` if the first read cannot install the catalog. |

For `article`, put the record ID inside the selected action object. Use `{"action":"citations","citations":{"id":"17611497"}}` for papers citing the article or `{"action":"references","references":{"id":"34096690"}}` for papers it cites. Both actions also accept `pmid` in place of `id`.

`help` supplies command contracts and examples. The `biomcp` tool takes CLI-style argument words in `args` for queries, help and supported maintenance commands. Run `version`, `skill`, `mcp-config` and `source list` from the command line. For the research guide, call `help` with `{"command":"skill render"}`. Use the typed `saved` tool for saved work in MCP, or `biomcp saved` at the command line. Research `fetch` takes an exact result ID from BioMCP `search`. It cannot open arbitrary web URLs.

MCP error messages name the typed tool, action and fields to use. Replace any bracketed placeholder with your value. Use the reply's `next` call when it supplies one. `error.option` and `error.valid_values` keep the command line spelling, such as `--section-limit` for the `section_limit` field. Commands reserved for the CLI must run there.

Typed calls return the JSON reply alone, with no summary line. Hosted restrictions apply in either mode, and hidden sources disappear from each action's schema. Typed mode follows `mcp_reply_form`. The result cap counts the JSON value once in either tool mode. Typed `next` entries carry `kind`, `name` and `arguments`, where `name` is an entity tool and `arguments` holds its `action` and action object. No entity tool syncs a bundle, so a `sync` step names the `biomcp` tool with the sync command's words, such as `{"args":["sync","gnomad-constraint-v4.1"]}`; HTTP and hosted replies, which refuse sync, leave that step out. Sections use the command's `section` field inside the action object. A section step, a section page's own call, and a refusal's corrected call may also carry `options`: the other arguments that call takes, under the action's own names, each with a placeholder such as `<YYYY-MM-DD>` to fill in. The CLI step carries the same `options` keyed by flag, such as `--decision-from`. Replies omit inherited CLI globals and server paths from these calls, and omit suggestions that the effective catalog cannot execute. Earlier typed tool names are retired; the [release notes](../../release/notes.md#typed-tool-names-for-0x-and-hosted-users) map each to its new tool and action.

The full typed list gives each tool’s inputs and points to its reply schema. Call `search_tools` with `{"name":"trial","output_schema":true}` (or another tool name) to load a definition with its output schema; omitting `output_schema` returns the smaller input definition without `outputSchema`. Entity tools, `help` and `saved` describe the reply envelope, result fields and one row’s fields when applicable. Each reply names its schema ID in its `schema` field, and each full-list description says to pass that ID to `biomcp schema <id>` for the full contract; `biomcp schema` lists every ID. Set `"mcp_typed_output_schema": false` to omit those on-demand output schemas. The shared `biomcp`, research `search` and `fetch` tools advertise their output schemas in both settings.

`mcp_skills` defaults to `true`. BioMCP serves the `biomcp-research` skill for multi-step evidence questions over stdio and HTTP. Clients can discover it through Skills over MCP or list and read its Markdown resources starting at `skill://biomcp-research/SKILL.md`. Hosted manifests omit worked examples that require excluded sources. Set `"mcp_skills": false` to disable skill discovery and resource reads.

`mcp_typed_enum_limit` sets the largest input choice list advertised inline (default 30). Larger lists use strings, with accepted values checked by the CLI parser. Each action's description names its section choices. Both settings apply only to typed discovery, and each tool's `action` list always names every action. This configuration lists the full typed catalog with the default choice limit.

```json
{
  "mcp_catalog": "full",
  "mcp_typed_enum_limit": 30
}
```

`mcp_typed_tool_limit` and `mcp_typed_definition_bytes` set positive ceilings on the typed catalog. The defaults are 20 tools and 192 KiB of compact UTF-8 definitions. Setting `"mcp_typed_output_schema": false` still changes the default byte ceiling to 128 KiB, even though detailed reply schemas are loaded on demand. An explicit `mcp_typed_definition_bytes` value overrides either default. These ceilings apply to the full typed list. The [settings reference](../../site/src/content/docs/reference/settings.md) gives each setting's type and default.

The 18-tool full `tools/list` catalog stays within its 196,608-byte ceiling. The size measures the `tools` array, including titles, descriptions, annotations and output schemas. The JSON-RPC envelope and server instructions are outside that count. A catalog exceeding either ceiling returns an error naming the required size and configured limits.

## MCP reply form

Set `mcp_reply_form` to choose where MCP tools put the JSON reply over stdio and HTTP. Each setting uses the same layout for successes and errors.

- `once` puts JSON in `structuredContent` and leaves `content` empty.
- `both` puts JSON in `structuredContent` and in a text block in `content`.
- `structured-only` puts JSON in `structuredContent` and includes a one-line note in `content`.
- `text-only` puts JSON in a text block in `content`.

Every server, with or without `--hosted`, defaults to `both`. The text block lets older clients read the reply. Set `"mcp_reply_form": "once"` if your client reads `structuredContent` and you want a single copy. Use `text-only` only with a client that ignores the output schema, since MCP requires structured results from tools that declare one. When included, the output schema describes the JSON value in every form. Next steps in MCP replies never carry the server's `--config` path.

For stdio sessions that negotiate `2024-11-05`, BioMCP always sends JSON in a text block. Tool listings for those sessions omit annotations and output schemas.
