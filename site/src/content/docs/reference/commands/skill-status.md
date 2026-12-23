---
title: biomcp skill status
head:
  - tag: title
    content: biomcp skill status command reference
description: "biomcp skill status: Reports whether the guide installed in a
  folder is missing, changed, out of date or current. See its options, limits
  and reply."
goal: Look up the arguments, sections and examples of biomcp skill status.
reader: A BioMCP user or agent checking one command
sidebar:
  label: skill status
kind: reference
verified: 2026-12-21
---

Report missing, unmanaged, locally_modified, stale or current guidance.

## Usage

```text
biomcp skill status [OPTIONS] <directory>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `directory` | string | yes |  |  | Directory to inspect or install BioMCP guidance. |

## Examples

```sh
biomcp skill status biomcp-guidance
```

## Next

[Give a shell agent the BioMCP skill](/getting-started/mcp-clients/agent-skill/) installs and checks the skill. The [commands index](/reference/commands/) lists every command.
