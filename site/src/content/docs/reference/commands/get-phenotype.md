---
title: biomcp get phenotype
head:
  - tag: title
    content: biomcp get phenotype command reference
description: "biomcp get phenotype: Reads one phenotype term by identifier, and
  optionally its synonyms, links, related diseases or genes."
goal: Look up the arguments, sections and examples of biomcp get phenotype.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get phenotype
kind: reference
verified: 2026-12-21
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

The reply is one JSON object. Its format is one of [`biomcp.phenotype-ancestors/2`](/schemas/phenotype-ancestors.json), [`biomcp.phenotype-card/7`](/schemas/phenotype-card.json), [`biomcp.phenotype-diseases/9`](/schemas/phenotype-diseases.json), [`biomcp.phenotype-genes/9`](/schemas/phenotype-genes.json), [`biomcp.phenotype-hierarchy/7`](/schemas/phenotype-hierarchy.json), [`biomcp.phenotype-synonyms/6`](/schemas/phenotype-synonyms.json), [`biomcp.phenotype-xrefs/6`](/schemas/phenotype-xrefs.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Diseases and phenotypes](/diseases-and-phenotypes/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
