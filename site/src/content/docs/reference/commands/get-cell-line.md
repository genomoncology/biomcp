---
title: biomcp get cell-line
head:
  - tag: title
    content: biomcp get cell-line command reference
description: "biomcp get cell-line: Reads one cell line by its ID, and
  optionally one named section such as its variants. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp get cell-line.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get cell-line
kind: reference
verified: 2026-12-21
---

Get cell line details and cross-references. Sources: cellosaurus.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get cell-line [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--section-limit` | integer | no | min 1, max 100 |  | Row limit (1–100) for one named section; not with all (source variation defaults to 3, others to 5). Value form: integer; example: --section-limit 100. |
| `--section-offset` | integer | no | min 0 |  | Offset within each independently requested collection. Value form: integer; example: --section-offset 1. |
| `id` (position 1) | string | yes |  |  | One exact primary accession or qualified source ID.<br />Form: get cell-line ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `names`, `identity`, `xrefs`, `variants`, `chembl`, `all` | Omit for the default card; all returns default first pages… (full rule with the sections).<br />Form: get cell-line ID SECTION; not --section. |

## Sections

Omit for the default card; all returns default first pages without --section-limit or --section-offset, and no assay count.

| Section | Description |
| --- | --- |
| `names` | Source display names. |
| `identity` | Independent species, diseases and qualified warnings. |
| `xrefs` | Complete source cross-reference rows. |
| `variants` | Complete source variation rows. |
| `chembl` | Exact accession-linked ChEMBL cell metadata. |
| `all` | Bounded first page of every named section. |

## Examples

```sh
biomcp get cell-line CVCL_2119
```

```sh
biomcp get cell-line CVCL_0004
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.cell-line-card/11`](/schemas/cell-line-card.json), [`biomcp.cell-line-chembl/9`](/schemas/cell-line-chembl.json), [`biomcp.cell-line-identity/8`](/schemas/cell-line-identity.json), [`biomcp.cell-line-names/7`](/schemas/cell-line-names.json), [`biomcp.cell-line-variants/9`](/schemas/cell-line-variants.json), [`biomcp.cell-line-xrefs/8`](/schemas/cell-line-xrefs.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Studies and cell lines](/studies-and-cell-lines/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
