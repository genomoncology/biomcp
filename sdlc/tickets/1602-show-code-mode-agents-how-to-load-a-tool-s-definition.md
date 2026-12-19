# 1602 — Show code mode agents how to load a tool's definition

Status: OPEN.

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
