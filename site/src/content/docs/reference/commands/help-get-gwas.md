---
title: biomcp help get gwas
description: "The BioMCP 1.0.0 command biomcp help get gwas: Show the help for
  biomcp get gwas."
goal: Look up the arguments, sections and examples of biomcp help get gwas.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get gwas
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get gwas.

The [`biomcp get gwas`](/reference/commands/get-gwas/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get gwas [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get gwas SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
