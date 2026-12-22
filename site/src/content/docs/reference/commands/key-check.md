---
title: biomcp key check
head:
  - tag: title
    content: biomcp key check command reference
description: "biomcp key check: Check one configured key with its publisher. See
  its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp key check.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key check
kind: reference
verified: 2026-12-21
---

Check one configured key with its publisher. Show whether it works and why a check failed.
Listed choices accept any letter case; replies use their listed spelling.

## Usage

```text
biomcp key check [OPTIONS] <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `source` (position 1) | string | yes |  | `ncbi`, `semantic-scholar`, `alphagenome`, `nci`, `openfda`, `ctgov` | Source to check.<br />Form: key check SOURCE; not --source. |

## Examples

```sh
biomcp help key check
```

## Reply

The reply is one JSON object. Its format is [`biomcp.key-check/1`](/schemas/key-check.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.
