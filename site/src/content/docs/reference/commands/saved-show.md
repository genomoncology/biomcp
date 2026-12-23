---
title: biomcp saved show
head:
  - tag: title
    content: biomcp saved show command reference
description: "biomcp saved show: Show every saved search, list and note, or the
  search or list with this name and its notes. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp saved show.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved show
kind: reference
verified: 2026-12-21
---

Show every saved search, list and note, or the search or list with this name and its notes.

## Usage

```text
biomcp saved show [NAME]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `NAME` | string | no |  |  | Saved search or list name, without regard to case. |

## Examples

```sh
biomcp saved show
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
