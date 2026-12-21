---
title: biomcp schema
description: "The BioMCP 1.0.0 command biomcp schema: Lists the schemas or
  prints the requested JSON Schema."
goal: Look up the arguments, sections and examples of biomcp schema.
reader: A BioMCP user or agent checking one command
sidebar:
  label: schema
kind: reference
verified: 2026-12-08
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

The reply is one JSON object. Its schema is [`biomcp.schema-catalog/5`](/reference/schemas/biomcp-schema-catalog-5/), whose page lists its fields.

## Next

[Reply schemas](/reference/schemas/) lists every reply schema. The [commands index](/reference/commands/) lists every command.
