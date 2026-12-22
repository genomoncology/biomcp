---
title: biomcp saved delete
head:
  - tag: title
    content: biomcp saved delete command reference
description: "biomcp saved delete: Delete a saved search, a list, a note or
  everything you saved. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved delete.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved delete
kind: reference
verified: 2026-12-21
---

Delete a saved search or list and its notes, one note with --note, or everything with --all; reply with what was deleted.

## Usage

```text
biomcp saved delete [OPTIONS] [NAME]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--all` | boolean | no |  |  | Delete every saved search, list and note. |
| `--note` | string | no |  |  | ID of one note to delete. |
| `NAME` | string | no |  |  | Saved search or list name. |

## Examples

```sh
biomcp saved list add braf-genes --entity gene BRAF
```

```sh
biomcp saved delete braf-genes
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
