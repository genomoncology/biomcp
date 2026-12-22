---
title: biomcp protein isoforms
head:
  - tag: title
    content: biomcp protein isoforms command reference
description: "biomcp protein isoforms: Lists the isoforms of one protein, five
  at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp protein isoforms.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein isoforms
kind: reference
verified: 2026-12-21
---

Get protein isoforms and alternative products. Sources: hgnc, uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp protein isoforms [OPTIONS] <accession>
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
biomcp protein isoforms P00533
```

```sh
biomcp protein isoforms P00533 --limit 1
```

## Reply

The reply is one JSON object. Its format is [`biomcp.protein-isoforms/5`](/schemas/protein-isoforms.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
