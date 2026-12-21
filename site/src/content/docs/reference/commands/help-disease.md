---
title: biomcp help disease
description: "The BioMCP 1.0.0 command biomcp help disease: Show the help for
  biomcp search disease and biomcp get disease."
goal: Look up the arguments, sections and examples of biomcp help disease.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help disease
kind: reference
verified: 2026-12-04
---

Show the help for biomcp search disease and biomcp get disease.

## Usage

```text
biomcp help disease [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help disease SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
