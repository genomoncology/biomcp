---
title: biomcp help help
description: "The BioMCP 1.0.0 command biomcp help help: Show the help for a
  help page, such as biomcp help help get gene."
goal: Look up the arguments, sections and examples of biomcp help help.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help help
kind: reference
verified: 2026-12-04
---

Show the help for a help page, such as biomcp help help get gene.

The [`biomcp help`](/reference/commands/help/) page lists that command's arguments and examples.

## Usage

```text
biomcp help help [OPTIONS] [command]...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `command` (position 1) | string | no |  |  | Command help path to describe.<br />Form: help help COMMAND; not --command. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
