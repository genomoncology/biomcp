---
title: biomcp key remove
head:
  - tag: title
    content: biomcp key remove command reference
description: "biomcp key remove: Removes a stored key. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp key remove.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key remove
kind: reference
verified: 2026-12-21
---

Remove a stored credential while preserving other settings.
Listed choices accept any letter case; replies use their listed spelling.

## Usage

```text
biomcp key remove [OPTIONS] <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `source` (position 1) | string | yes |  | `ncbi`, `semantic-scholar`, `orcid`, `oncokb`, `alphagenome`, `nci`, `openfda` | Source credential name to register or remove.<br />Form: key remove SOURCE; not --source. |

## Examples

```sh
biomcp key remove oncokb
```

## Reply

The reply is one JSON object. Its format is [`biomcp.registered-keys/6`](/schemas/registered-keys.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
