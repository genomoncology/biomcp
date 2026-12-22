---
title: biomcp search disease
head:
  - tag: title
    content: biomcp search disease command reference
description: "biomcp search disease: Finds disease concepts by text or lists
  cancer sites. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search disease.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search disease
kind: reference
verified: 2026-12-21
---

Search diseases and their identifiers. Sources: hpo, ols, seer.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search disease [OPTIONS] [text]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--hpo-release` | string | no |  |  | HPO tag (vYYYY-MM-DD). Omit for latest. Value form: string; example: --hpo-release v2026-12-09. |
| `--limit` | integer | no | min 1, max 50 |  | Rows per page. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Row offset. Value form: integer; example: --offset 1. |
| `--ontology` | string | no |  | `mondo`, `doid`, `ncit` | OLS ontology, default MONDO. Value form: string; example: --ontology mondo. |
| `--phenotype` | array | no | max 20 |  | Each HPO ID or a descendant must have a positive annotation.<br />Value form: repeatable values (repeat the flag); example: biomcp search disease --source hpo --phenotype HP:0001083. |
| `--source` | string | no |  | `ols`, `seer`, `hpo` | HPO for --phenotype, OLS by default, SEER for sites. Value form: string; example: --source seer. |
| `text` (position 1) | string | no |  |  | Search text or optional SEER site name.<br />Form: search disease TEXT; not --text. |

## Sources

`--source` picks the source to ask: [ols](/sources/ols/), [seer](/sources/seer/), [hpo](/sources/hpo/).

## Examples

```sh
biomcp search disease --source seer --limit 1
```

```sh
biomcp search disease --source seer --limit 1 --offset 1
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.disease-hpo-page/1`](/schemas/disease-hpo-page.json), [`biomcp.disease-page/7`](/schemas/disease-page.json), [`biomcp.disease-sites/7`](/schemas/disease-sites.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Diseases and phenotypes](/diseases-and-phenotypes/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
