---
title: biomcp schema
head:
  - tag: title
    content: biomcp schema command reference
description: "biomcp schema: Lists the schemas or prints the requested JSON
  Schema. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp schema.
reader: A BioMCP user or agent checking one command
sidebar:
  label: schema
kind: reference
verified: 2026-12-21
---

List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.

## Usage

```text
biomcp schema [OPTIONS] [artifact-id]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `artifact-id` (position 1) | string | no |  |  | Artifact ID to print; omit it to list available schemas.<br />Form: schema ARTIFACT-ID; not --artifact-id. |

## Examples

```sh
biomcp schema
```

```sh
biomcp schema biomcp.help/7
```

## Reply

The reply is one JSON object. Its format is [`biomcp.schema-catalog/5`](/schemas/schema-catalog.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Reply formats](/reference/schemas/) explains a reply and lists every format. The [commands index](/reference/commands/) lists every command.
