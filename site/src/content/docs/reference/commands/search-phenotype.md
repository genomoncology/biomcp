---
title: biomcp search phenotype
head:
  - tag: title
    content: biomcp search phenotype command reference
description: "biomcp search phenotype: Searches Monarch for Human Phenotype
  Ontology (HP) terms by text. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search phenotype.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search phenotype
kind: reference
verified: 2026-12-21
---

Search human phenotypes in HPO. Sources: monarch.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search phenotype [OPTIONS] <text>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--group` | string | no |  | `genes`, `diseases` | HP IDs only: rank genes, the default, or diseases. Value form: string; example: --group diseases. |
| `--limit` | integer | no | min 1, max 50 |  | Maximum source headers, default five. Value form: integer; example: --limit 3. |
| `--metric` | string | no |  | `ancestor-information-content`, `jaccard-similarity`, `phenodigm-score` | HP IDs only: the Monarch similarity metric to rank by. Value form: string; example: --metric phenodigm-score. |
| `--offset` | integer | no | min 0 |  | Source row offset; a ranked HP ID set has no further pages. Value form: integer; example: --offset 0. |
| `--search-mode` | string | no |  | `hybrid`, `full` | HP IDs only: hybrid (default) or slower full. Value form: string; example: --search-mode full. |
| `--source` | string | no |  | `monarch` | Monarch only; HPO search is unsupported. Value form: string; example: --source monarch. |
| `text` (position 1) | string | yes |  |  | Unchanged exact term search text, or HP IDs separated by commas to rank genes or diseases for the set.<br />Form: search phenotype TEXT; not --text. |

## Sources

`--source` picks the source to ask: [monarch](/sources/monarch-initiative/).

## Examples

```sh
biomcp search phenotype HP:0001263,HP:0001252,HP:0001250 --limit 3
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.phenotype-matches/2`](/schemas/phenotype-matches.json), [`biomcp.phenotype-search/7`](/schemas/phenotype-search.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Diseases and phenotypes](/diseases-and-phenotypes/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
