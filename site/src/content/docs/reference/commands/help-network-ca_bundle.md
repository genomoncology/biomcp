---
title: biomcp help network ca_bundle
description: "The BioMCP 1.0.0 command biomcp help network ca_bundle: Shows how
  to make BioMCP trust a private certificate authority."
goal: Look up the arguments, sections and examples of biomcp help network ca_bundle.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help network ca_bundle
kind: reference
verified: 2026-12-03
---

Set ca_bundle in config.json to a PEM certificate file. These roots add to platform trust for every source. Keep certificate verification enabled.

## Usage

```text
biomcp help network ca_bundle
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
