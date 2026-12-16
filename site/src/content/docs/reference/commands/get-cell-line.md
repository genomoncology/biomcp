---
title: biomcp get cell-line
description: "The BioMCP 1.0.0 command biomcp get cell-line: Reads one cell line
  by its ID, and optionally one named section such as its variants."
goal: Look up the arguments, sections and examples of biomcp get cell-line.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get cell-line
kind: reference
verified: 2026-12-16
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

The reply is one JSON object. Its schema is one of [`biomcp.cell-line-card/11`](/reference/schemas/biomcp-cell-line-card-11/), [`biomcp.cell-line-chembl/9`](/reference/schemas/biomcp-cell-line-chembl-9/), [`biomcp.cell-line-identity/8`](/reference/schemas/biomcp-cell-line-identity-8/), [`biomcp.cell-line-names/7`](/reference/schemas/biomcp-cell-line-names-7/), [`biomcp.cell-line-variants/9`](/reference/schemas/biomcp-cell-line-variants-9/), [`biomcp.cell-line-xrefs/8`](/reference/schemas/biomcp-cell-line-xrefs-8/), whose page lists its fields.

## Next

The [cell-line guide](/user-guide/cell-line/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
