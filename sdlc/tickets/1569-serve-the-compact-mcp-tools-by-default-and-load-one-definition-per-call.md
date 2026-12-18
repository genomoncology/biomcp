# 1569 — Serve the compact MCP tools by default and load one definition per call

Status: OPEN.

## Outcome

`biomcp serve` with no mode or catalog options lists the two compact tools, `search_tools` and `call_tool`. `--catalog full` and `--tool-mode single` still give today's other two forms.

## Decisions

- Ian, 2026-12-18, chose compact as the hosted default with full as an option, and approved the plan that makes local the same.
- PM decision 2026-12-18: both defaults change, `ToolMode` to typed and `McpCatalog` to compact. Changing only the catalog does nothing locally, because the catalog applies only in typed mode and the default mode is single.
- PM decision 2026-12-18: `search_tools` loads one definition per call by `name`. Remove `names` from the advertised schema and guidance, and tell callers to make parallel calls. Pairs such as `article` with `trial` still pass the roughly 20 KB at which common clients cut a reply.

## Starts from

- `crates/biomcp/src/config/file.rs` (`ToolMode`, `McpCatalog`), `crates/biomcp/src/mcp/discovery.rs`, `crates/biomcp/src/grammar/local.rs`.
- Docs: `docs/reference/mcp-tools.md`, `docs/configuration.md`, `site/src/content/docs/reference/mcp-server.md`, `reference/settings.md`, `getting-started/mcp-clients.mdx`, `answers/mcp-server-for-pubmed.mdx`, `upgrade-from-0-9.mdx`, `release/notes.md`. Check `mcp-config` output, `server.json` and `manifest.json` too.

## Keeps

- Explicit configuration and flags win over the defaults. Full and single catalogs are unchanged.

## Proof

- A stdio session with no options lists exactly the two compact tools and completes a `trial` search through `call_tool`.
- `--catalog full` and `--tool-mode single` list what they list today.
- Every documented setup still works as written, and the upgrade page says how to keep the old `biomcp` tool.

## Defers

- Hosted logs and the hosted tools page, which are a biomcp-hosting ticket.
