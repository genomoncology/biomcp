# 1573 — Offer search and fetch beside the compact MCP tools

Status: OPEN.

## Outcome

A setting adds the research tools `search` and `fetch` to the compact MCP list, so a server can offer four tools instead of two. It is off by default.

## Why

1569 makes compact the default, which lists only `search_tools` and `call_tool`. OpenAI's page (https://developers.openai.com/api/docs/mcp, read 2026-12-18) says an MCP server "should implement two read-only tools: `search` and `fetch`" to work with ChatGPT deep research and company knowledge. It does not say ordinary chat needs them, or what happens without them. Hosted will use compact, and ChatGPT is one of its launch clients.

## Decisions

- PM decision 2026-12-18: an option, off by default, so hosted can turn it on in configuration if the ChatGPT connection test shows it is needed. The two tools keep their current shapes.
- PM decision 2026-12-18: full and single catalogs do not change, since both already list these tools.

## Starts from

- `crates/biomcp/src/mcp/discovery.rs` (`tools`), `crates/biomcp/src/config/file.rs`, the settings reference and the ChatGPT page under `site/src/content/docs/getting-started/mcp-clients/`.

## Proof

- With the option on, compact lists exactly four tools, and `search` then `fetch` work when called directly. With it off, it lists two.

## Defers

- Turning it on for hosted, which waits for the ChatGPT test in biomcp-hosting 0006.

Depends on: 1569
