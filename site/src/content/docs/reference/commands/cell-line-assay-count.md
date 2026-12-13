---
title: biomcp cell-line assay-count
description: "The BioMCP 1.0.0 command biomcp cell-line assay-count: Counts the
  ChEMBL assays recorded for one cell line."
goal: Look up the arguments, sections and examples of biomcp cell-line assay-count.
reader: A BioMCP user or agent checking one command
sidebar:
  label: cell-line assay-count
kind: reference
verified: 2026-12-13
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

The reply is one JSON object. Its schema is [`biomcp.cell-line-assay-count/8`](/reference/schemas/biomcp-cell-line-assay-count-8/), whose page lists its fields.

## Next

The [cell-line guide](/user-guide/cell-line/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
