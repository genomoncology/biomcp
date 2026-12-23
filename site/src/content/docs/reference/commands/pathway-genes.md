---
title: biomcp pathway genes
head:
  - tag: title
    content: biomcp pathway genes command reference
description: "biomcp pathway genes: Lists the genes and gene products of one
  pathway. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp pathway genes.
reader: A BioMCP user or agent checking one command
sidebar:
  label: pathway genes
kind: reference
verified: 2026-12-21
---

List genes in a biological pathway. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp pathway genes [OPTIONS] <id> [details]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--gene-products` | boolean | no |  |  | Keep only Reactome gene-product references. The left_out field counts the rest by namespace. WikiPathways already returns distinct HGNC genes. Value form: boolean; example: --gene-products. |
| `--limit` | integer | no | min 1, max 200 |  | Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50. |
| `--offset` | integer | no | min 0 |  | Offset within the retained selected relation. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Immutable relation snapshot. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Checked source-owned human pathway identity.<br />Form: pathway genes ID DETAILS; not --id. |
| `details` (position 2) | string | no |  | `details` | Include every physical entity context for these references; never clips source text.<br />Form: pathway genes ID DETAILS; not --details. |

## Examples

```sh
biomcp pathway genes R-HSA-5673001
```

```sh
biomcp pathway genes R-HSA-5673001 details
```

## Reply

The reply is one JSON object. Its format is [`biomcp.pathway-genes/11`](/schemas/pathway-genes.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
