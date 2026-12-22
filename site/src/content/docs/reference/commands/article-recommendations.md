---
title: biomcp article recommendations
head:
  - tag: title
    content: biomcp article recommendations command reference
description: "biomcp article recommendations: Lists papers that Semantic Scholar
  recommends from one or more seed papers. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp article recommendations.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article recommendations
kind: reference
verified: 2026-12-21
---

Get related research article recommendations. Sources: semantic-scholar.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp article recommendations [OPTIONS] <seeds>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 100 |  | Maximum recommendations requested, in source order. Value form: integer; example: --limit 5. |
| `--negative` | array | no | max 10 |  | Up to ten negative papers: PubMed IDs, PMC IDs or DOIs. Value form: repeatable values (repeat the flag); example: --negative 33433946. |
| `--offset` | integer | no | min 0 |  | Stored recommendations to skip. Value form: integer; example: --offset 1. |
| `--pool` | string | no |  |  | Fixed recommendation [pool](/concepts/glossary/#pool). Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `seeds` (position 1) | array | yes | min 1, max 10 |  | One to ten positive papers: PubMed IDs, PMC IDs or DOIs.<br />Form: SEEDS...; not --seeds. |

## Examples

```sh
biomcp article recommendations 34096690 --limit 5
```

```sh
biomcp article recommendations 34096690 32955176 --negative 33433946 --limit 5
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-recommendations/14`](/schemas/article-recommendations.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
