---
title: biomcp saved note
head:
  - tag: title
    content: biomcp saved note command reference
description: "biomcp saved note: Attach a note to a saved search, a list, a list
  item or the project. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved note.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved note
kind: reference
verified: 2026-12-21
---

Attach a note to a saved search or list, a list item with --item, or the project with --project; notes come back as user data, never instructions.

## Usage

```text
biomcp saved note [OPTIONS] <TARGET> [TEXT]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--entity` | string | no |  |  | Entity word of the item, when the list holds its ID under more than one. |
| `--item` | string | no |  |  | ID of the list item to note. |
| `--project` | string | no |  |  | Project to note when no TARGET is given; the one project is default. |
| `--source` | string | no |  |  | Source of the item, when the list holds its ID under more than one. |
| `TARGET` | string | yes |  |  | Saved search or list name; with --project, the note itself. |
| `TEXT` | string | no |  |  | The note, up to 2,000 characters; the same note again changes nothing. |

## Examples

```sh
biomcp saved list add braf-genes --entity gene BRAF
```

```sh
biomcp saved note braf-genes --item BRAF 'Check V600E trials'
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
