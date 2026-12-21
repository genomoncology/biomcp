---
title: biomcp help key semantic-scholar
description: "The BioMCP 1.0.0 command biomcp help key semantic-scholar: Shows
  how to set the Semantic Scholar key: the key name and its environment
  variable."
goal: Look up the arguments, sections and examples of biomcp help key
  semantic-scholar.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help key semantic-scholar
kind: reference
verified: 2026-12-03
---

Show credential registration and environment fallback names.

## Usage

```text
biomcp help key semantic-scholar
```

## The key

`biomcp help key semantic-scholar` reports these settings for the semantic-scholar key:

| Setting | Value |
| --- | --- |
| Set it with | `biomcp key set semantic-scholar` (a free key raises the request limit) |
| Source it unlocks | [semantic-scholar](/sources/semantic-scholar/) |
| Field in config.json | `keys.semantic_scholar_api_key` |
| Environment variable | `S2_API_KEY` |

[Keys and configuration](/getting-started/api-keys/) shows how to set it.

## Reply

The reply is one JSON object. Its schema is [`biomcp.key/6`](/reference/schemas/biomcp-key-6/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
