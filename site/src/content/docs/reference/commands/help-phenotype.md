---
title: biomcp help phenotype
description: "The BioMCP 1.0.0 command biomcp help phenotype: Show the help for
  biomcp search phenotype and biomcp get phenotype."
goal: Look up the arguments, sections and examples of biomcp help phenotype.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help phenotype
kind: reference
verified: 2026-12-04
---

Show the help for biomcp search phenotype and biomcp get phenotype.

## Usage

```text
biomcp help phenotype [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help phenotype SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
