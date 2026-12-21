---
title: biomcp help pgx
description: "The BioMCP 1.0.0 command biomcp help pgx: Show the help for biomcp
  search pgx and biomcp get pgx."
goal: Look up the arguments, sections and examples of biomcp help pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help pgx
kind: reference
verified: 2026-12-04
---

Show the help for biomcp search pgx and biomcp get pgx.

## Usage

```text
biomcp help pgx [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help pgx SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
