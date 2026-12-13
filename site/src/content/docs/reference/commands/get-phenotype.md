---
title: biomcp get phenotype
description: "The BioMCP 1.0.0 command biomcp get phenotype: Reads one phenotype
  term by identifier, and optionally its synonyms, links, related diseases or
  genes."
goal: Look up the arguments, sections and examples of biomcp get phenotype.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get phenotype
kind: reference
verified: 2026-12-13
---

Get human phenotype details and relationships. Sources: hpo, monarch, ols.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get phenotype [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--section-limit` | integer | no | min 1, max 50 |  | Default five text/link rows, one complete association row or 50 ancestors. Value form: integer; example: --section-limit 1. |
| `--section-offset` | integer | no | min 0 |  | Source section row offset. Value form: integer; example: --section-offset 0. |
| `--snapshot` | string | no |  |  | Retained exact source reply for local text and link pages; unsupported for diseases, genes and ancestors. Value form: string; example: --snapshot &lt;snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--source` | string | no |  | `hpo`, `monarch`, `ols` | HPO or Monarch for cards, synonyms and xrefs; Monarch only for hierarchy, diseases and genes; OLS only for ancestors. Defaults to HPO for cards, synonyms and xrefs, OLS for ancestors, otherwise Monarch. Value form: string; example: --source monarch. |
| `id` (position 1) | string | yes |  |  | Exact HP identifier.<br />Form: get phenotype ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `synonyms`, `xrefs`, `hierarchy`, `diseases`, `genes`, `ancestors` | Absent means the source identity card… (full rule with the sections).<br />Form: get phenotype ID SECTION; not --section. |

## Sections

Absent means the source identity card.

| Section | Description |
| --- | --- |
| `synonyms` | Source synonyms. |
| `xrefs` | Source cross references. |
| `hierarchy` | Source direct parent and child links. |
| `diseases` | Direct disease links. |
| `genes` | Direct human gene links. |
| `ancestors` | Every ancestor term up to the ontology root, from OLS. |

## Sources

`--source` picks the source to ask: [hpo](/sources/hpo/), [monarch](/sources/monarch-initiative/), [ols](/sources/ols/).

## Examples

```sh
biomcp get phenotype HP:0000001
```

```sh
biomcp get phenotype HP:0000001 --source monarch
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.phenotype-ancestors/2`](/reference/schemas/biomcp-phenotype-ancestors-2/), [`biomcp.phenotype-card/7`](/reference/schemas/biomcp-phenotype-card-7/), [`biomcp.phenotype-diseases/9`](/reference/schemas/biomcp-phenotype-diseases-9/), [`biomcp.phenotype-genes/9`](/reference/schemas/biomcp-phenotype-genes-9/), [`biomcp.phenotype-hierarchy/7`](/reference/schemas/biomcp-phenotype-hierarchy-7/), [`biomcp.phenotype-synonyms/6`](/reference/schemas/biomcp-phenotype-synonyms-6/), [`biomcp.phenotype-xrefs/6`](/reference/schemas/biomcp-phenotype-xrefs-6/), whose page lists its fields.

## Next

The [phenotype guide](/user-guide/phenotype/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
