---
title: biomcp health
head:
  - tag: title
    content: biomcp health command reference
description: "biomcp health: Reports source terms and availability. Use
  --offline to check policy without contacting sources. See its options, limits
  and reply."
goal: Look up the arguments, sections and examples of biomcp health.
reader: A BioMCP user or agent checking one command
sidebar:
  label: health
kind: reference
verified: 2026-12-21
---

Report publisher terms and bounded source reachability; at most one page for each implemented source.

## Usage

```text
biomcp health [OPTIONS]
```

## Examples

```sh
biomcp health --offline
```

## Reply

The reply is one JSON object. Its format is [`biomcp.health/7`](/schemas/health.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Data sources](/sources/) checks that sources answer and turns a use group off. The [commands index](/reference/commands/) lists every command.
