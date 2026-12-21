---
title: biomcp help get pgx
description: "The BioMCP 1.0.0 command biomcp help get pgx: Show the help for
  biomcp get pgx."
goal: Look up the arguments, sections and examples of biomcp help get pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get pgx
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get pgx.

The [`biomcp get pgx`](/reference/commands/get-pgx/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get pgx [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get pgx SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
