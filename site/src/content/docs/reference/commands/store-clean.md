---
title: biomcp store clean
description: "The BioMCP 1.0.0 command biomcp store clean: Removes expired
  replies and stored searches from the local cache."
goal: Look up the arguments, sections and examples of biomcp store clean.
reader: A BioMCP user or agent checking one command
sidebar:
  label: store clean
kind: reference
verified: 2026-12-04
---

Remove expired replies, [pools](/concepts/glossary/#pool) and snapshots and older incompatible cache files. Return removal counts in one bounded reply. Fresh state and [bundles](/concepts/glossary/#bundle) remain.

## Usage

```text
biomcp store clean [OPTIONS]
```

## Examples

```sh
biomcp store clean
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.store-clean/5`](/reference/schemas/biomcp-store-clean-5/), whose page lists its fields.

## Next

[Local data](/local-data/) downloads bundles and cleans the store. The [commands index](/reference/commands/) lists every command.
