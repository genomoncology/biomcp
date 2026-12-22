---
title: biomcp protein complexes
head:
  - tag: title
    content: biomcp protein complexes command reference
description: "biomcp protein complexes: Lists the Complex Portal complexes that
  hold one protein, five at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp protein complexes.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein complexes
kind: reference
verified: 2026-12-21
---

List human Complex Portal complexes. Sources: complex-portal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp protein complexes [OPTIONS] <accession>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 200 |  | Five rows by default, at most 200. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Source or retained page offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `accession` (position 1) | string | yes |  |  | Exact source protein sequence identity.<br />Form: ACCESSION; not --accession. |

## Examples

```sh
biomcp protein complexes P00533
```

```sh
biomcp protein complexes P00533 --limit 1
```

## Reply

The reply is one JSON object. Its format is [`biomcp.protein-complexes/7`](/schemas/protein-complexes.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
