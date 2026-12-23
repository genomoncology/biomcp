---
title: biomcp store clean
head:
  - tag: title
    content: biomcp store clean command reference
description: "biomcp store clean: Removes expired replies and stored searches
  from the local cache. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp store clean.
reader: A BioMCP user or agent checking one command
sidebar:
  label: store clean
kind: reference
verified: 2026-12-21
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

The reply is one JSON object. Its format is [`biomcp.store-clean/5`](/schemas/store-clean.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Local data](/local-data/) downloads bundles and cleans the store. The [commands index](/reference/commands/) lists every command.
