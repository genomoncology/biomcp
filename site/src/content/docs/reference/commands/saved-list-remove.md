---
title: biomcp saved list remove
head:
  - tag: title
    content: biomcp saved list remove command reference
description: "biomcp saved list remove: Remove items with these IDs from a list.
  See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved list remove.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved list remove
kind: reference
verified: 2026-12-21
---

Remove items with these IDs from a list.

## Usage

```text
biomcp saved list remove [OPTIONS] <NAME> <ID>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--entity` | string | no |  |  | Entity of the saved item. |
| `--source` | string | no |  |  | Source of the saved item. Use default for items saved without a source. |
| `ID` | string | yes |  |  | IDs to remove. |
| `NAME` | string | yes |  |  | List name. |

## Examples

```sh
biomcp saved list add braf-genes --entity gene BRAF
```

```sh
biomcp saved list remove braf-genes BRAF
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
