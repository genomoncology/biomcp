---
title: biomcp saved list add
head:
  - tag: title
    content: biomcp saved list add command reference
description: "biomcp saved list add: Add record IDs that get ENTITY accepts to a
  list, making the list when it is new. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved list add.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved list add
kind: reference
verified: 2026-12-21
---

Add record IDs that get [ENTITY](/concepts/progressive-disclosure/) accepts to a list, making the list when it is new.

## Usage

```text
biomcp saved list add [OPTIONS] --entity <entity> <NAME> <ID>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--entity` | string | yes |  |  | Entity word of the get command, such as gene or trial. |
| `--note` | string | no |  |  | A note kept with each added item, up to 2,000 characters. |
| `--source` | string | no |  |  | Source the IDs belong to, when the get command's IDs are source-specific. |
| `ID` | string | yes |  |  | Exact IDs the get command accepts. |
| `NAME` | string | yes |  |  | List name, up to 80 characters. |

## Examples

```sh
biomcp saved list add braf-genes --entity gene BRAF
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
