---
title: biomcp search pgx
head:
  - tag: title
    content: biomcp search pgx command reference
description: "biomcp search pgx: Finds pharmacogenomic records using the
  selectors the chosen source supports. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search pgx
kind: reference
verified: 2026-12-21
---

Search CPIC pairs or ClinPGx clinical annotations. Sources: clinpgx, cpic.
Choices ignore case. Replies use listed spelling.
Paging: --limit and --offset.

## Usage

```text
biomcp search pgx [OPTIONS] --source <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--cpic-level` | string | no |  |  | Exact CPIC level, including B/C. Value form: string; example: B/C; only with --source cpic. |
| `--drug` | string | no |  |  | Drug name for CPIC or ClinPGx. Value form: string; example: warfarin. |
| `--gene` | string | no |  |  | Gene symbol for CPIC pairs. Value form: string; example: DPYD; only with --source cpic. |
| `--limit` | integer | no | min 1, max 100 |  | Rows per source page. Value form: integer; example: 1. |
| `--offset` | integer | no | min 0 |  | Source offset. Value form: integer; example: 0. |
| `--source` | string | yes |  | `cpic`, `clinpgx` | Source of pairs or clinical annotations. Value form: string; example: cpic. |
| `--variant` | string | no |  |  | dbSNP rsID for ClinPGx. Value form: string; example: rs12777823; only with --source clinpgx. |

## Sources

`--source` picks the source to ask: [cpic](/sources/cpic/), [clinpgx](/sources/pharmgkb/).

## Examples

```sh
biomcp search pgx --gene DPYD --source cpic
```

```sh
biomcp search pgx --gene DPYD --source cpic --limit 1 --cpic-level B/C
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.pgx-discovery/2`](/schemas/pgx-discovery.json), [`biomcp.pgx-page/8`](/schemas/pgx-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[CPIC guidelines and gene-drug pairs](/how-to/pgx-guidelines/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
