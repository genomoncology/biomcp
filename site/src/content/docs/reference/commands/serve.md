---
title: biomcp serve
head:
  - tag: title
    content: biomcp serve command reference
description: "biomcp serve: Runs BioMCP as an MCP server over standard input and
  output, or over HTTP. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp serve.
reader: A BioMCP user or agent checking one command
sidebar:
  label: serve
kind: reference
verified: 2026-12-21
---

Serve MCP over stdio or --http [ADDR]. Non-loopback binds require --allow-host HOST or http.allowed_hosts; neither authenticates callers. HTTP refuses sync, store clean and --fresh. Stdio saves refuse --replace. --hosted requires --http and refuses file saves, health details, sync, store clean, --fresh and key commands with a usage.mcp_unavailable error. MCP revisions: 2026-07-28, 2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05 (stdio only). --rate-share scales only keyed hosted source rates. Hosted HTTP calls have bounded work and one whole-call deadline. Send MCP-Protocol-Version on HTTP requests. Without it, initialize uses its requested legacy revision; other requests default to 2025-03-26. Unsupported headers return HTTP 400.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp serve [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--allow-host` | string | no |  |  | Allow an HTTP Host authority; required for non-loopback listeners. Value form: string; example: --allow-host api.example.org. |
| `--catalog` | string | no |  | `full`, `compact` | Choose the typed MCP catalog. Compact lists search_tools and call_tool. Full lists every tool. Default compact. Value form: string; example: --catalog full. |
| `--hosted` | boolean | no |  | `true`, `false` | Serve behind a hosting front end; requires --http. Refuses host file saves, health details and store or key changes over MCP. Value form: boolean; example: --hosted. |
| `--http` | string | no |  |  | Listen on an HTTP address; omit its value for the loopback default. Value form: string; example: --http 127.0.0.1:8080. |
| `--http-max-calls` | string | no |  |  | Limit tool calls in flight. Value form: string; example: --http-max-calls 8. |
| `--http-max-connections` | string | no |  |  | Limit open HTTP connections; must cover --http-max-calls. Value form: string; example: --http-max-connections 64. |
| `--rate-share` | string | no |  |  | Use this share of keyed source rates in hosted mode (greater than 0, at most 1). Value form: string; example: --rate-share 1. |
| `--saved-folder` | string | no |  |  | Keep each account's saved work in hosted mode under DIR, in the folder its account header names. Value form: string; example: --saved-folder &lt;saved-folder&gt; (syntax; replace the placeholder with your retained value). |
| `--tool-mode` | string | no |  | `single`, `typed` | Offer typed tools, or single for the biomcp CLI-argument tool with search and fetch; default typed. Value form: string; example: --tool-mode single. |

## Examples

```sh
biomcp help serve
```

## Next

[Run as a server](/getting-started/remote-http/) starts the HTTP server. The [commands index](/reference/commands/) lists every command.
