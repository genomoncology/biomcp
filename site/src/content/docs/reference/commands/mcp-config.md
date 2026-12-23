---
title: biomcp mcp-config
head:
  - tag: title
    content: biomcp mcp-config command reference
description: "biomcp mcp-config: Prints the configuration an MCP client needs to
  start BioMCP. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp mcp-config.
reader: A BioMCP user or agent checking one command
sidebar:
  label: mcp-config
kind: reference
verified: 2026-12-21
---

Print MCP configuration with this executable’s absolute path. JSON formats name their top-level object and retain released client aliases. The codex client prints its shell registration command. No source requests or key reads.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp mcp-config [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--client` | string | no |  | `mcp-servers`, `json`, `claude-desktop`, `claude-code`, `cursor`, `cline`, `servers`, `vscode`, `codex` | Choose a JSON client or the codex shell registration command; default mcp-servers. Value form: string; example: --client mcp-servers. |

## Examples

```sh
biomcp mcp-config
```

## Next

[Connect an agent](/getting-started/mcp-clients/) adds the server to each client. The [commands index](/reference/commands/) lists every command.
