---
title: biomcp search gene
head:
  - tag: title
    content: biomcp search gene command reference
description: "biomcp search gene: Finds human genes by text, by cytoband, or
  both. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search gene.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search gene
kind: reference
verified: 2026-12-21
---

Search human genes by name, identifier or cytoband, and ClinGen dosage regions by cytoband or GRCh38 interval. Sources: clingen, hgnc.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search gene [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--band` | string | no |  |  | A cytoband prefix. Also lists ClinGen dosage regions whose band span contains it, such as 15q12 in 15q11.2-q13.1. Value form: string; example: --band 9p21.3. |
| `--limit` | integer | no | min 1, max 200 |  | Number of results per page. Value form: integer; example: --limit 50. |
| `--locus-group` | string | no |  | `protein_coding`, `non_coding_rna`, `pseudogene`, `phenotype`, `other` | Optional HGNC locus group intersected with the selector. Value form: string; example: --locus-group pseudogene. |
| `--offset` | integer | no | min 0 |  | Number of results to skip. Value form: integer; example: --offset 24. |
| `--region` | string | no |  |  | A GRCh38 interval, such as chr16:29600000-30200000. Selects overlapping ClinGen dosage regions; it adds no genes. Value form: string; example: --region chr16:29600000-29700000. |
| `--regions-only` | boolean | no |  |  | Return only the ClinGen dosage regions that the band, interval or ISCA ID matches, without gene rows. Value form: boolean; example: --regions-only. |
| `query` (position 1) | string | no |  |  | Words matched against symbols, previous symbols, aliases and names; a ClinGen ISCA ID, such as ISCA-37400, returns that region.<br />Form: search gene QUERY; not --query. |

## Examples

```sh
biomcp search gene KRAS
```

```sh
biomcp search gene p16
```

## Reply

The reply is one JSON object. Its format is [`biomcp.gene-page/10`](/schemas/gene-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
