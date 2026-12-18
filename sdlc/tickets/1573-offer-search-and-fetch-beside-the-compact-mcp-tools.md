# 1573 — Offer search and fetch beside the compact MCP tools

Status: COMPLETE.
Landed: e8fbd5fe3c6973694e9ab764265f146d70d83d64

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

## Report

- Added `mcp_compact_research_tools` (boolean, default `false`) in `crates/biomcp/src/config/file.rs` (including `diagnose`), `crates/biomcp/src/config/mcp.rs`, and `crates/biomcp/src/config.rs`.
- Added `discovery::compact_tools` in `crates/biomcp/src/mcp/discovery.rs` and wired it from `crates/biomcp/src/mcp/rpc.rs`. When `mcp_compact_research_tools` is `true`, compact `tools/list` appends `research::tools(context.root)` (`search` and `fetch` with their unchanged shapes) after `search_tools` and `call_tool`, for four tools total. Kept `discovery::tools` unchanged so `release/tools.py` continues verifying the plain two-tool default. Full (18 tools) and single (3 tools) catalogs are unchanged.
- Updated `site/src/data/config-defaults.yaml`, `site/src/data/config-settings.yaml`, `site/src/content/docs/reference/settings.md`, `docs/reference/mcp-tools.md`, `site/src/content/docs/reference/mcp-server.md`, `site/src/content/docs/getting-started/mcp-clients/chatgpt.mdx`, and `site/src/content/docs/getting-started/mcp-clients.mdx`.
- Added outside-in proof `mcp-typed-discovery/compact-research-tools` in `crates/biomcp/tests/runner/typed_discovery.rs` and `crates/biomcp/tests/runner/protocol.rs`. Verified red (`m5:2197`) before implementation and green with `clippy`, `make docs-check`, and `make site-build` (`m5:2205`).
- 1569 comparison proof (`mcp-parity/typed-baseline-and-replay-guards`): no current doc or script sets `BIOMCP_TYPED_BASELINE` (`scripts/typed_tools_check.sh` was removed in 0715 / `4983fb9dc`; originally it pointed to the pre-typed-mode binary `ed9c36a96`). In `m5:2197`, confirmed unset `BIOMCP_TYPED_BASELINE` fails as expected, then built pre-1569 `f0f9400767817f66153f20dc49652c989465eeb6` (the parent of 1569, where plain `serve --offline` defaulted to single mode) in an isolated temp dir + target dir and ran `mcp-parity/typed-baseline-and-replay-guards`: passed (1 passed, 0 failed in 15.42s); 1569 did not break it.
- Deferred: enabling `mcp_compact_research_tools` on hosted waits for the ChatGPT test in biomcp-hosting 0006.
