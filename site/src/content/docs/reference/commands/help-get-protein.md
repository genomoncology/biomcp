---
title: biomcp help get protein
description: "The BioMCP 1.0.0 command biomcp help get protein: Show the help
  for biomcp get protein."
goal: Look up the arguments, sections and examples of biomcp help get protein.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get protein
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get protein.

The [`biomcp get protein`](/reference/commands/get-protein/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get protein [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get protein SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
