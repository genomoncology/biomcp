---
title: biomcp help diagnostic
description: "The BioMCP 1.0.0 command biomcp help diagnostic: Show the help for
  biomcp search diagnostic and biomcp get diagnostic."
goal: Look up the arguments, sections and examples of biomcp help diagnostic.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help diagnostic
kind: reference
verified: 2026-12-04
---

Show the help for biomcp search diagnostic and biomcp get diagnostic.

## Usage

```text
biomcp help diagnostic [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help diagnostic SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
