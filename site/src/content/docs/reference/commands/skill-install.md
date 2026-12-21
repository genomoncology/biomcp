---
title: biomcp skill install
description: "The BioMCP 1.0.0 command biomcp skill install: Installs the agent
  guide into a folder."
goal: Look up the arguments, sections and examples of biomcp skill install.
reader: A BioMCP user or agent checking one command
sidebar:
  label: skill install
kind: reference
verified: 2026-12-03
---

Install into DIR/skills/biomcp; a skills or biomcp directory is accepted directly. Existing files remain unchanged without --force.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp skill install [OPTIONS] <directory>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--force` | boolean | no |  |  | Repair managed files; retain unrelated files. Value form: boolean; example: --force. |
| `directory` | string | yes |  |  | Directory to inspect or install BioMCP guidance. |

## Examples

```sh
biomcp skill install biomcp-guidance
```

## Next

[Give a shell agent the BioMCP skill](/getting-started/mcp-clients/agent-skill/) installs and checks the skill. The [commands index](/reference/commands/) lists every command.
