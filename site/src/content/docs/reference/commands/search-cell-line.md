---
title: biomcp search cell-line
head:
  - tag: title
    content: biomcp search cell-line command reference
description: "biomcp search cell-line: Finds cell lines by name in Cellosaurus.
  See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search cell-line.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search cell-line
kind: reference
verified: 2026-12-21
---

Search cell lines by name or identifier. Sources: cellosaurus.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search cell-line [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--disease` | string | no |  |  | Cellosaurus disease: NCIt name or ID, such as Melanoma or C3224 (melanoma); a name matches as a phrase, without narrower NCIt diseases. Value form: string; example: --disease Melanoma. |
| `--exclude-derived` | boolean | no |  |  | Leave out lines derived from a parent line; needs another search term. Value form: boolean; example: --exclude-derived. |
| `--gene` | string | no |  |  | Gene symbol, alias or previous symbol (for example KRAS); looked up in HGNC first and matched under the approved symbol. Value form: string; example: --gene KRAS. |
| `--limit` | integer | no | min 1, max 25 |  | Source page size. Value form: integer; example: --limit 25. |
| `--mutation` | string | no |  |  | Cellosaurus variation text, as the source writes it (for example p.Gly12Asp). Value form: string; example: --mutation p.Gly12Asp. |
| `--offset` | integer | no | min 0 |  | Source start offset. Value form: integer; example: --offset 0. |
| `--protein` | string | no |  |  | Protein change, sent in the source's spelling (G12D is sent as p.Gly12Asp). Value form: string; example: --protein G12D. |
| `--species` | string | no |  |  | Cellosaurus species: NCBI Taxonomy name or ID (for example Homo sapiens or 9606). Value form: string; example: --species 'Homo sapiens'. |
| `query` (position 1) | string | no |  |  | Exact source query from the positional argument.<br />Form: search cell-line QUERY; not --query. |

## Examples

```sh
biomcp search cell-line MOLM13
```

```sh
biomcp search cell-line 'MV4;11'
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.cell-line-filtered-page/4`](/schemas/cell-line-filtered-page.json), [`biomcp.cell-line-page/10`](/schemas/cell-line-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Studies and cell lines](/studies-and-cell-lines/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
