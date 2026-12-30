---
title: MCP server tools
head:
  - tag: title
    content: "BioMCP MCP tools: names, inputs and safety"
description: Every tool the BioMCP MCP server offers, with inputs, search and
  fetch support for ChatGPT, and what a tool can change on your computer.
goal: Look up the MCP tools, their arguments and descriptions.
reader: A developer connecting an MCP client to BioMCP
kind: reference
verified: 2026-12-29
---

[Connect an agent](/getting-started/mcp-clients/) to set up a client, or [run an HTTP server](/getting-started/remote-http/) to configure a network listener.

## Default tools

A plain `biomcp serve` advertises 2 tools, which reach every [typed tool](#typed-entity-tools).

### search_tools

| Argument | Type | Required |
| --- | --- | --- |
| `query` | string | no |
| `name` | string | no |
| `output_schema` | boolean | no |

Annotations: `readOnlyHint` true, `destructiveHint` false, `openWorldHint` false, `idempotentHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Find tools by task (query) or load one input schema per call by name. Make
parallel calls for several.
```

### call_tool

| Argument | Type | Required |
| --- | --- | --- |
| `name` | string | yes |
| `arguments` | object | yes |

Annotations: `readOnlyHint` false.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Run a typed tool with its arguments.
```

## Single mode tools

`biomcp serve --tool-mode single` advertises 3 tools.

### biomcp

| Argument | Type | Required |
| --- | --- | --- |
| `args` | array of string | yes |

Annotations: `readOnlyHint` false, `destructiveHint` false, `openWorldHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Run a supported BioMCP command with CLI-style arguments. Example:
{"args":["help"]}. Start with help for the command map, help <entity> for source
reads, help <command> for options, and help skill render for the agent guide.
Check the JSON reply's status, problems and next commands before using the
evidence.
```

### search

| Argument | Type | Required |
| --- | --- | --- |
| `query` | string | yes |

Annotations: `readOnlyHint` true, `destructiveHint` false, `openWorldHint` true, `idempotentHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Search BioMCP source headers. Prefix a CLI entity and its arguments, or supply
article query text.
```

### fetch

| Argument | Type | Required |
| --- | --- | --- |
| `id` | string | yes |

Annotations: `readOnlyHint` true, `destructiveHint` false, `openWorldHint` true, `idempotentHint` true.

Description sent to the client, with its lines wrapped at 80 characters:

```text
Read a BioMCP record by exact search result ID. Web URLs are unsupported.
Returns Markdown with source metadata.
```

## Search and fetch

For research clients that expect two read-only tools, set `"mcp_compact_research_tools": true` to add `search` and `fetch` to the default pair. Single mode includes them too.

Give `search` an [entity](/concepts/progressive-disclosure/) and arguments such as `gene BRAF --limit 2`, or plain article text. Pass a result ID such as `gene HGNC:1097` to `fetch` to read the record in Markdown with its sources. Use the `biomcp` tool for rows without an exact record ID. A remote client needs a reachable [HTTP server](/getting-started/remote-http/) with authentication in front of it.

**Never include patient names, record numbers or other identifying details.** Your search words go to the public sources.

## What the tools can change

Over stdio, `call_tool` can run the `biomcp` tool with your configuration and cache.

- `sync` downloads a [bundle](/local-data/) into the store.
- `store clean` removes expired local state and older cache files.
- `--fresh` requests data again instead of using a cached reply.
- File saves such as `article text --save` create files. They cannot overwrite a file over MCP.
- In typed mode, the default, the separate `saved` tool can write and delete [saved searches, lists and notes](/how-to/saved-work/). The `biomcp` tool cannot run `saved`.

HTTP refuses sync, cleanup, fresh reads and file saves. Saved work over HTTP requires `--saved-folder` and is separate for each account. Both transports refuse `key` commands.

## Typed entity tools

| Tool | Actions | Example arguments |
| --- | --- | --- |
| `gene` | `search`, `get`, `pgx`, `pgx_get`, `gwas` | `{"action":"get","get":{"id":"BRAF"}}` |
| `variant` | `search`, `get`, `normalize`, `assertions`, `population`, `recurrence`, `gwas`, `gwas_get` | `{"action":"get","get":{"id":"rs113488022"}}` |
| `disease` | `search`, `get`, `gwas` | `{"action":"get","get":{"id":"NCIT:C3224","source":"ols"}}` |
| `drug` | `search`, `get`, `pgx_get` | `{"action":"get","get":{"id":"NDA021588","section":"approvals"}}` (Gleevec, imatinib) |
| `trial` | `search`, `get`, `document`, `organization_search`, `biomarker_search`, `biomarker_get` | `{"action":"search","search":{"condition":["melanoma"]}}` |
| `article` | `search`, `get`, `text`, `pdf`, `supplement`, `citations`, `references`, `citation_evidence`, `recommendations`, `author_search`, `author_get`, `author_papers`, `grant_search` | `{"action":"search","search":{"query":"AKT1 E17K"}}` |
| `protein` | `search`, `get`, `features`, `isoforms`, `domains`, `complexes`, `complex_members`, `structures`, `sequence` | `{"action":"get","get":{"id":"P04637"}}` |
| `pathway` | `search`, `get`, `genes`, `events` | `{"action":"search","search":{"query":"MAPK"}}` |
| `phenotype` | `search`, `get` | `{"action":"search","search":{"query":"seizure"}}` |
| `adverse_event` | `search`, `get` | `{"action":"search","search":{"drug":["imatinib"]}}` |
| `diagnostic` | `search`, `get` | `{"action":"search","search":{"gene":"BRCA1","source":"gtr"}}`. On a fresh store, run `biomcp sync gtr` first. |
| `cell_line` | `search`, `get`, `assays` | `{"action":"search","search":{"query":"A375"}}` |
| `study` | `search`, `get`, `gwas`, `gwas_get` | `{"action":"search","search":{"query":"melanoma"}}`. Run `biomcp sync cbioportal-studies` if the first read cannot install the catalog. |
| `saved` | `show`, `save_search`, `changed`, `list_add`, `list_remove`, `note`, `export`, `delete` | — |
| `help` | Direct arguments: `command` | — |
| `biomcp` | Direct arguments: `args` | — |
| `search` | Direct arguments: `query` | — |
| `fetch` | Direct arguments: `id` | — |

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

A call that worked without this is answered as before. A call that could mean two things is refused, and where each of them would run, `next` holds them all: an ID or limit given twice with different values, a gene with two reviewed proteins such as CDKN2A, or an ID that two actions take. A call is also refused when reading it would leave out something you sent. `open` as a status or a `state` is refused, because it could mean recruiting trials or a place. So is a `state` with another country.

An option sent as `null`, an empty text or an empty list counts as not sent when a call is read this way, so it never decides what a call means.

When no protein is found for a gene, or a source doesn't answer, the reply says so instead of answering something else. `not_read` holds the call that was not read and the `reason`, such as "No reviewed human protein was found for XIST, so protein features with position 45, limit 1 was not read."

For CPIC pair levels, call `gene` with `{"action":"pgx","pgx":{"source":"cpic","drug":"oxcarbazepine"}}`. Read `genesymbol` and `cpiclevel` in each row of `result.items`. To list pairs for one gene, replace `"drug":"oxcarbazepine"` with `"gene":"HLA-A"`. Recommendations and guidelines use `pgx_get` with a gene. If you give only a drug, the error's first `next` call lists its gene pairs. In compact mode, pass the step's `name` and `arguments` to `call_tool`.

For `article`, put the record ID inside the selected action object. Use `{"action":"citations","citations":{"id":"17611497"}}` for papers citing the article or `{"action":"references","references":{"id":"34096690"}}` for papers it cites. Both actions also accept `pmid` in place of `id`.

`help` supplies command contracts and examples. The `biomcp` tool takes CLI-style argument words in `args` for queries, help and supported maintenance commands. Run `version`, `skill`, `mcp-config` and `source list` from the command line. For the research guide, call `help` with `{"command":"skill render"}`. Use the typed `saved` tool for saved work in MCP, or `biomcp saved` at the command line. Research `fetch` takes an exact result ID from BioMCP `search`. It cannot open arbitrary web URLs.

MCP error messages name the typed tool, action and fields to use. Replace any bracketed placeholder with your value. Use the reply's `next` call when it supplies one. `error.option` and `error.valid_values` keep the command line spelling, such as `--section-limit` for the `section_limit` field. Commands reserved for the CLI must run there.

Typed calls return the JSON reply alone, with no summary line. Hosted restrictions apply in either mode, and hidden sources disappear from each action's schema. Typed mode follows `mcp_reply_form`. The result cap counts the JSON value once in either tool mode. Typed `next` entries carry `kind`, `name` and `arguments`, where `name` is an entity tool and `arguments` holds its `action` and action object. No entity tool syncs a bundle, so a `sync` step names the `biomcp` tool with the sync command's words, such as `{"args":["sync","gnomad-constraint-v4.1"]}`; HTTP and hosted replies, which refuse sync, leave that step out. Sections use the command's `section` field inside the action object. A section step, a section page's own call, and a refusal's corrected call may also carry `options`: the other arguments that call takes, under the action's own names, each with a placeholder such as `<YYYY-MM-DD>` to fill in. The CLI step carries the same `options` keyed by flag, such as `--decision-from`. Replies omit inherited CLI globals and server paths from these calls, and omit suggestions that the effective catalog cannot execute. Earlier typed tool names are retired; the [release notes](/upgrade-from-0-9/#steps) map each to its new tool and action.

The full typed list gives each tool’s inputs and points to its reply schema. Call `search_tools` with `{"name":"trial","output_schema":true}` (or another tool name) to load a definition with its output schema; omitting `output_schema` returns the smaller input definition without `outputSchema`. Entity tools, `help` and `saved` describe the reply [envelope](/results/), result fields and one row’s fields when applicable. Each reply names its schema ID in its `schema` field, and each full-list description says to pass that ID to `biomcp schema <id>` for the full contract; `biomcp schema` lists every ID. Set `"mcp_typed_output_schema": false` to omit those on-demand output schemas. The shared `biomcp`, research `search` and `fetch` tools advertise their output schemas in both settings.

`mcp_skills` defaults to `true`. BioMCP serves the `biomcp-research` skill for multi-step evidence questions over stdio and HTTP. Clients can discover it through Skills over MCP or list and read its Markdown resources starting at `skill://biomcp-research/SKILL.md`. Hosted manifests omit worked examples that require excluded sources. Set `"mcp_skills": false` to disable skill discovery and resource reads.

`mcp_typed_enum_limit` sets the largest input choice list advertised inline (default 30). Larger lists use strings, with accepted values checked by the CLI parser. Each action's description names its section choices. Both settings apply only to typed discovery, and each tool's `action` list always names every action. This configuration lists the full typed catalog with the default choice limit.

```json
{
  "mcp_catalog": "full",
  "mcp_typed_enum_limit": 30
}
```

`mcp_typed_tool_limit` and `mcp_typed_definition_bytes` set positive ceilings on the typed catalog. The defaults are 20 tools and 192 KiB of compact UTF-8 definitions. Setting `"mcp_typed_output_schema": false` still changes the default byte ceiling to 128 KiB, even though detailed reply schemas are loaded on demand. An explicit `mcp_typed_definition_bytes` value overrides either default. These ceilings apply to the full typed list. The [settings reference](/reference/settings/) gives each setting's type and default.

The 18-tool full `tools/list` catalog stays within its 196,608-byte ceiling. The size measures the `tools` array, including titles, descriptions, annotations and output schemas. The JSON-RPC envelope and server instructions are outside that count. A catalog exceeding either ceiling returns an error naming the required size and configured limits.

## MCP reply form

Set `mcp_reply_form` to choose where MCP tools put the JSON reply over stdio and HTTP. Each setting uses the same layout for successes and errors.

- `once` puts JSON in `structuredContent` and leaves `content` empty.
- `both` puts JSON in `structuredContent` and in a text block in `content`.
- `structured-only` puts JSON in `structuredContent` and includes a one-line note in `content`.
- `text-only` puts JSON in a text block in `content`.

Every server, with or without `--hosted`, defaults to `both`. The text block lets older clients read the reply. Set `"mcp_reply_form": "once"` if your client reads `structuredContent` and you want a single copy. Use `text-only` only with a client that ignores the output schema, since MCP requires structured results from tools that declare one. When included, the output schema describes the JSON value in every form. Next steps in MCP replies never carry the server's `--config` path.

For stdio sessions that negotiate `2024-11-05`, BioMCP always sends JSON in a text block. Tool listings for those sessions omit annotations and output schemas.
