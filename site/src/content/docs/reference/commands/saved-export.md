---
title: biomcp saved export
head:
  - tag: title
    content: biomcp saved export command reference
description: "biomcp saved export: Export every saved search, list, note and
  kept search snapshot as typed JSON. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved export.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved export
kind: reference
verified: 2026-12-21
---

Export every saved search, list, note and kept search snapshot as typed JSON.

## Usage

```text
biomcp saved export
```

## Examples

```sh
biomcp saved export
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
