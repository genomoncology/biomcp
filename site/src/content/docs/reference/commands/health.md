---
title: biomcp health
description: "The BioMCP 1.0.0 command biomcp health: Reports source terms and
  availability. Use --offline to check policy without contacting sources."
goal: Look up the arguments, sections and examples of biomcp health.
reader: A BioMCP user or agent checking one command
sidebar:
  label: health
kind: reference
verified: 2026-12-04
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

The reply is one JSON object. Its schema is [`biomcp.health/7`](/reference/schemas/biomcp-health-7/), whose page lists its fields.

## Next

[Data sources](/sources/) checks that sources answer and turns a use group off. The [commands index](/reference/commands/) lists every command.
