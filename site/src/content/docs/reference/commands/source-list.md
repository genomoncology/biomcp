---
title: biomcp source list
head:
  - tag: title
    content: biomcp source list command reference
description: "biomcp source list: List the source names a hosted request may
  leave out. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp source list.
reader: A BioMCP user or agent checking one command
sidebar:
  label: source list
kind: reference
verified: 2026-12-21
---

List the source names a hosted request may leave out.

## Usage

```text
biomcp source list [OPTIONS]
```

## Examples

```sh
biomcp source list
```

## Reply

The reply is one JSON object. Its format is [`biomcp.switchable-sources/2`](/schemas/switchable-sources.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.
