---
title: biomcp source
head:
  - tag: title
    content: biomcp source command reference
description: "biomcp source: List source names as JSON. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp source.
reader: A BioMCP user or agent checking one command
sidebar:
  label: source
kind: reference
verified: 2026-12-21
---

List source names as JSON. No source requests or key reads.

## Usage

```text
biomcp source [OPTIONS] [COMMAND]
```

## Examples

```sh
biomcp source list
```

## Reply

The reply is one JSON object. Its format is [`biomcp.switchable-sources/2`](/schemas/switchable-sources.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
