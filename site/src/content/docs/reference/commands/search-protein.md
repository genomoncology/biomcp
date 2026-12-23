---
title: biomcp search protein
head:
  - tag: title
    content: biomcp search protein command reference
description: "biomcp search protein: Finds reviewed human UniProt proteins by
  text or by gene, five at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search protein.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search protein
kind: reference
verified: 2026-12-21
---

Search reviewed human proteins in UniProt. Sources: uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search protein [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--gene` | string | no |  |  | Gene symbol, alias or previous symbol; looked up in HGNC first and searched under the approved symbol. Value form: string; example: --gene BRAF. |
| `--limit` | integer | no | min 1, max 25 |  | Five rows by default; no more than 25. Value form: integer; example: --limit 25. |
| `--offset` | integer | no | min 0 |  | Source/retained result offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Exact retained collection identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--reviewed` | boolean | no |  |  | Reviewed human scope stays enabled; unreviewed search is deferred. Value form: boolean; example: --reviewed. |
| `query` (position 1) | string | no |  |  | Exact text, exclusive with gene.<br />Form: search protein QUERY; not --query. |

## Examples

```sh
biomcp search protein --gene BRAF
```

```sh
biomcp search protein EGFR
```

## Reply

The reply is one JSON object. Its format is [`biomcp.protein-page/6`](/schemas/protein-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
