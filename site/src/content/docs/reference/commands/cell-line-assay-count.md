---
title: biomcp cell-line assay-count
head:
  - tag: title
    content: biomcp cell-line assay-count command reference
description: "biomcp cell-line assay-count: Counts the ChEMBL assays recorded
  for one cell line. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp cell-line assay-count.
reader: A BioMCP user or agent checking one command
sidebar:
  label: cell-line assay-count
kind: reference
verified: 2026-12-21
---

Get a cell line's ChEMBL assay count. Sources: chembl.

## Usage

```text
biomcp cell-line assay-count [OPTIONS] <id>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `id` (position 1) | string | yes |  |  | Exact ChEMBL cell identity returned by metadata.<br />Form: cell-line assay-count ID; not --id. |

## Examples

```sh
biomcp cell-line assay-count CHEMBL3706573
```

```sh
biomcp cell-line assay-count CHEMBL3706573 --fresh
```

## Reply

The reply is one JSON object. Its format is [`biomcp.cell-line-assay-count/8`](/schemas/cell-line-assay-count.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Studies and cell lines](/studies-and-cell-lines/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
