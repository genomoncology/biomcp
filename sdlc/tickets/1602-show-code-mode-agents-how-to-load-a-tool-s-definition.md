# 1602 — Show code mode agents how to load a tool's definition

Status: COMPLETE.
Landed: ba7a5f14b614f0fb3e2ef13eabfadca3510d42ad

## Outcome

An agent in code mode sees how to load a tool's definition, and a wrong first call tells it the right one.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- Code mode shows `search_tools(args: unknown)`. In five MCP plus code mode runs (`cd3-bispecific-rems`, `cepheus-daratumumab`, `fda-aems-eu-signals`, `histone-h3-nomenclature`, `tgct-us-eu-precedent`) agents called a tool with `{}` to learn its shape, and two of them then made no successful BioMCP data call. Agents in that setup used BioMCP on about 24 of 48 questions.
- The `search_tools` input schema uses `oneOf` and `not`. That these cause `unknown` is likely but not proven.
- `call_tool {"name":"drug","arguments":{}}` is refused, and its next step is `help` with an empty command, which returns 7 KB of command line help.
- `help` refuses `gene get` and `variant search`, the order the tools themselves use.

## Starts from

- `search_tool` in `crates/biomcp/src/mcp/discovery.rs`, and tickets 1566, 1567 and 1569.

## Decisions

- PM decision 2026-12-19: give `search_tools` a plain object schema with described properties, and keep the either-or check in the server with a clear message.
- A call with missing or wrong arguments offers `search_tools {"name": TOOL}` as its first next step.
- `search_tools` results by query say that `name` loads the definition.
- `help` accepts either word order.
- Keep the starting list small. Report its size before and after.

## Proof

- MCP cases for the schema, both argument forms, both together, neither, an empty call to each tool, and both word orders. Say in the report what BotAssembly's code mode shows before and after.

## Defers

- Changes to the full tool list.

## Report

### Cause verification
- **Reproduced `search_tools(args: unknown)` in BotAssembly code mode:** Verified against installed `@earendil-works/pi-codemode` (`dist/discovery.js` `TypeWriter.type` and `dist/declarations.js` `schemaToType`). `oneOf` alone caused `unknown`: both type renderers inspect `oneOf` before `type: "object"`/`properties`, and each `{"required":[...]}` branch lacks `type`/`properties`/`additionalProperties`, collapsing `search_tools` to `args: unknown` in `api("biomcp")` and `args: { [key: string]: unknown; }` in `codemodeSection`. `not` is ignored by `pi-codemode`. Removing both `oneOf` and `not` gives a plain object schema with described properties while the server enforces the either-or and `output_schema`-with-`name`-only rules with clear `-32602` messages.
- **Reproduced `call_tool {"name":"drug","arguments":{}}` refusal:** `typed::rejected` defaulted `next` to `["help"]` (`help {"command":""}`), returning 7 KB of CLI help.
- **Reproduced `help` word order refusals:** `help gene get` was refused as an invalid section (`option: "section"`) and `help variant search`/`help variant get` as `usage.unknown_command`.

### Starting list size (compact `tools/list`)
- **Before:** 2 tools, 1,224 bytes.
- **After:** 2 tools, 1,312 bytes (+88 bytes, within the 1,500-byte ceiling).

### BotAssembly code mode rendering (before vs after)
- **`api("biomcp")` before:**
  `tools.mcp__biomcp__search_tools(args: unknown): Promise<string>;`
- **`api("biomcp")` after:**
  `tools.mcp__biomcp__search_tools(args: { query?: string /* Task words to find matching tools. Pass query or name, not both */; name?: string /* Tool name to load its input schema, e.g. drug or trial */; output_schema?: boolean /* Omit for normal use. Set true with name for reply schemas */ }): Promise<string>;`
- **`codemodeSection` before:**
  `declare const tools: { mcp__biomcp__search_tools(args: { [key: string]: unknown; }): Promise<string>; };`
- **`codemodeSection` after:**
  renders all three optional properties (`name?: string`, `output_schema?: boolean`, `query?: string`) with their descriptions and `@pattern \S` tags.

### What changed
- `crates/biomcp/src/mcp/discovery.rs`: plain object schema with described properties on `search_tools` (no `oneOf`/`not`), explicit `-32602` messages for `search_tools` and `call_tool` (neither, both, `query` + `output_schema`, unknown/blank/invalid arguments, missing `arguments`), and `note` on `search_tools` query results instructing callers to load a tool's definition with `search_tools {"name": "..."}`.
- `crates/biomcp/src/mcp/rpc.rs`: surface `discovery::target` error messages on `-32602`.
- `crates/biomcp/src/mcp/typed.rs`: track the called tool for all typed tools (`saved`, `help`, `biomcp`, `search`, `fetch`, and entity tools), return structured `usage.arguments` refusals for missing/wrong arguments on `help`/`biomcp`/`search`/`fetch` in compact mode, and prepend `{"kind":"configure","name":"search_tools","arguments":{"name":TOOL}}` as `next[0]` (dropping bare empty-command `help`) on argument usage refusals in compact mode. Full and single catalogs are unchanged.
- `crates/biomcp/src/grammar/entry.rs`: accept `help` in either word order (`help gene get`, `help variant search`, `help drug get approvals`, `help population variant`, and tool-name underscores like `cell_line search`/`adverse_event get`).
- Tests: `crates/biomcp/tests/runner/typed_discovery.rs`, `crates/biomcp/tests/runner/protocol.rs`, `crates/biomcp/tests/runner/typed_dispatch.rs`, `crates/biomcp/tests/runner/word_order.rs`.
