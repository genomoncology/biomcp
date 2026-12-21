---
title: biomcp help get trial
description: "The BioMCP 1.0.0 command biomcp help get trial: Show the help for
  biomcp get trial."
goal: Look up the arguments, sections and examples of biomcp help get trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help get trial
kind: reference
verified: 2026-12-04
---

Show the help for biomcp get trial.

The [`biomcp get trial`](/reference/commands/get-trial/) page lists that command's arguments and examples.

## Usage

```text
biomcp help get trial [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `section` (position 1) | string | no |  |  | One section of the get command to describe.<br />Form: help get trial SECTION; not --section. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
