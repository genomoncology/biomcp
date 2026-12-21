---
title: biomcp saved show
description: "The BioMCP 1.0.0 command biomcp saved show: Show every saved
  search, list and note, or the search or list with this name and its notes."
goal: Look up the arguments, sections and examples of biomcp saved show.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved show
kind: reference
verified: 2026-12-04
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

The reply is one JSON object. Its schema is [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.
