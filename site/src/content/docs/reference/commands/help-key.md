---
title: biomcp help key
description: "The BioMCP 1.0.0 command biomcp help key: Show the help for biomcp
  key, or name a credential source to show its key settings."
goal: Look up the arguments, sections and examples of biomcp help key.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help key
kind: reference
verified: 2026-12-04
---

Show the help for biomcp key, or name a credential source to show its key settings.
Listed choices accept any letter case; replies use their listed spelling.

The [`biomcp key`](/reference/commands/key/) page lists that command's arguments and examples.

## Usage

```text
biomcp help key [OPTIONS] [source] [COMMAND]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `source` (position 1) | string | no |  | `ncbi`, `semantic-scholar`, `orcid`, `oncokb`, `alphagenome`, `nci`, `openfda` | Credential source to describe.<br />Form: help key SOURCE; not --source. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
