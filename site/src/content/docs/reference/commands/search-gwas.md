---
title: biomcp search gwas
head:
  - tag: title
    content: biomcp search gwas command reference
description: "biomcp search gwas: Find GWAS Catalog associations by trait, gene,
  variant, study or PubMed ID. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search gwas.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search gwas
kind: reference
verified: 2026-12-21
---

Search genetic associations in GWAS Catalog. Sources: gwas.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search gwas [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--extended-geneset` | boolean | no |  |  | Source extended gene set; requires gene. Value form: boolean; example: --extended-geneset. |
| `--gene` | string | no |  |  | Exact source mapped gene; legacy positional query aliases this field. Value form: string; example: --gene FGFR2. |
| `--include-child-traits` | boolean | no |  |  | Source child-trait expansion; requires trait_id. Value form: boolean; example: --include-child-traits. |
| `--limit` | integer | no | min 1, max 50 |  | Maximum association rows. Value form: integer; example: --limit 3. |
| `--offset` | integer | no | min 0 |  | Source association offset. Value form: integer; example: --offset 3. |
| `--p-value` | string | no |  |  | Inclusive positive probability in scientific notation. Requires the default p-value-ascending order; no sort option is available. The qualifying total stays unknown until the ordered walk reaches its end. Value form: string; example: --p-value 4e-254. |
| `--pool` | string | no |  |  | Retained threshold walk identity; requires a threshold. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--pubmed` | string | no |  |  | Exact source publication identity. Value form: string; example: --pubmed 17529967. |
| `--studies` | boolean | no |  |  | Return the publication's studies. Value form: boolean; example: --studies. |
| `--study` | string | no |  |  | Exact source study accession. Value form: string; example: --study GCST000035. |
| `--trait` | string | no |  |  | Exact source efo_trait label; never searches reported_trait prose. Value form: string; example: --trait 'Alzheimer disease'. |
| `--trait-id` | string | no |  |  | Exact source ontology identity. Value form: string; example: --trait-id MONDO_0004989. |
| `--variant` | string | no |  |  | Exact source rsID. Value form: string; example: --variant rs2981582. |
| `query` (position 1) | string | no |  |  | Exact source mapped gene; legacy positional query aliases this field.<br />Form: search gwas QUERY; not --query. |

## Examples

```sh
biomcp search gwas --pubmed 17529967 --limit 3
```

```sh
biomcp search gwas --variant rs2981582
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.gwas-page/10`](/schemas/gwas-page.json), [`biomcp.gwas-study-page/3`](/schemas/gwas-study-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Diseases and phenotypes](/diseases-and-phenotypes/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
