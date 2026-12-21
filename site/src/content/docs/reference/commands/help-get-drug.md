---
title: biomcp help get drug
description: "The BioMCP 1.0.0 command biomcp help get drug: Show the help for
  biomcp get drug."
goal: Look up the arguments, sections and examples of biomcp help get drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get drug
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get drug.

The [`biomcp get drug`](/reference/commands/get-drug/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get drug [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get drug SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
