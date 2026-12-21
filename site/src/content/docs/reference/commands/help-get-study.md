---
title: biomcp help get study
description: "The BioMCP 1.0.0 command biomcp help get study: Show the help for
  biomcp get study."
goal: Look up the arguments, sections and examples of biomcp help get study.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get study
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get study.

The [`biomcp get study`](/reference/commands/get-study/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get study [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get study SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
