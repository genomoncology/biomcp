---
title: biomcp help study
description: "The BioMCP 1.0.0 command biomcp help study: Show the help for
  biomcp search study and biomcp get study."
goal: Look up the arguments, sections and examples of biomcp help study.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help study
kind: reference
verified: 2026-12-04
---

Show the help for biomcp search study and biomcp get study.

## Usage

```text
biomcp help study [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help study SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
