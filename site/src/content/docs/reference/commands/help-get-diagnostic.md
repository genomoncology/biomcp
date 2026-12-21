---
title: biomcp help get diagnostic
description: "The BioMCP 1.0.0 command biomcp help get diagnostic: Show the help
  for biomcp get diagnostic."
goal: Look up the arguments, sections and examples of biomcp help get diagnostic.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get diagnostic
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get diagnostic.

The [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get diagnostic [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get diagnostic SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
