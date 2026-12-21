---
title: biomcp help key alphagenome
description: "The BioMCP 1.0.0 command biomcp help key alphagenome: Shows how to
  set the AlphaGenome key: the key name and its environment variable."
goal: Look up the arguments, sections and examples of biomcp help key alphagenome.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help key alphagenome
kind: reference
verified: 2026-12-03
---

Show credential registration and environment fallback names.

## Usage

```text
biomcp help key alphagenome
```

## The key

`biomcp help key alphagenome` reports these settings for the alphagenome key:

| Setting | Value |
| --- | --- |
| Set it with | `biomcp key set alphagenome` |
| Source it unlocks | [alphagenome](/sources/alphagenome/) |
| Field in config.json | `keys.alphagenome_api_key` |
| Environment variable | `ALPHAGENOME_API_KEY` |

[Keys and configuration](/getting-started/api-keys/) shows how to set it.

## Reply

The reply is one JSON object. Its schema is [`biomcp.key/6`](/reference/schemas/biomcp-key-6/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
