---
title: biomcp search author
head:
  - tag: title
    content: biomcp search author command reference
description: "biomcp search author: Searches by author name and returns the
  selected source’s matches. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search author.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search author
kind: reference
verified: 2026-12-21
---

Search research paper authors. Sources: pubmed, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search author [OPTIONS] <query>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 25 |  | Bounded source page size. Value form: integer; example: --limit 5. |
| `--offset` | integer | no | min 0 |  | Source offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained page identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--source` | string | no |  | `semantic-scholar`, `pubmed`, `auto` | Source; auto uses PubMed if Semantic Scholar is off.<br />PubMed accepts names or topics and returns unresolved names on papers. Value form: string; example: --source semanticscholar. |
| `query` (position 1) | string | yes |  |  | Exact query from the positional argument.<br />Form: search author QUERY; not --query. |

## Sources

`--source` picks the source to ask: [semantic-scholar](/sources/semantic-scholar/), [pubmed](/sources/pubmed/).

## Examples

```sh
biomcp search author 'Louis Williams'
```

```sh
biomcp search author 'Louis Williams' --source semanticscholar
```

## Reply

The reply is one JSON object. Its format is [`biomcp.author-page/7`](/schemas/author-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
