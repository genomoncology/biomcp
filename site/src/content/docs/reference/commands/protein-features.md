---
title: biomcp protein features
head:
  - tag: title
    content: biomcp protein features command reference
description: "biomcp protein features: Lists UniProt features of one protein,
  five at a time, filtered by type or residue. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp protein features.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein features
kind: reference
verified: 2026-12-21
---

Get protein features by residue or region. Sources: hgnc, uniprot.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp protein features [OPTIONS] <accession>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 200 |  | Five rows by default, at most 200. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Source or retained page offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--position` | integer | no | min 1, max 4294967295 |  | Source one-based residue; zero fails during deserialization. Value form: integer; example: --position 1. |
| `--type` | string | no |  |  | Exact UniProt source label, without an alias map. Value form: string; example: --type 'Transit peptide'. |
| `accession` (position 1) | string | yes |  |  | Exact source protein sequence identity.<br />Form: ACCESSION; not --accession. |

## Examples

```sh
biomcp protein features P00533
```

```sh
biomcp protein features P00533 --limit 1
```

## Reply

The reply is one JSON object. Its format is [`biomcp.protein-features/8`](/schemas/protein-features.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
