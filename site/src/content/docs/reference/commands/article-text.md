---
title: biomcp article text
head:
  - tag: title
    content: biomcp article text command reference
description: "biomcp article text: Reads one part of an article's full text,
  finds matching passages, or saves the text as Markdown. See its options,
  limits and reply."
goal: Look up the arguments, sections and examples of biomcp article text.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article text
kind: reference
verified: 2026-12-21
---

Read body text. A bare PMID starts at part 1. Sources: europepmc, pmc-oa, pubmed.
Options apply to every listed source unless noted.
Paging: --offset.

## Usage

```text
biomcp article text [OPTIONS] <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--find` | string | no |  |  | Case-insensitive exact text to find. Value form: string; example: --find AXIN2. |
| `--offset` | integer | no | min 0 |  | Number of matching rows already returned. Value form: integer; example: --offset 0. |
| `--part` | integer | no | min 1 |  | One-based body part. Bare PMIDs start at 1. Other IDs default to the abstract card. Value form: integer; example: --part 1. |
| `--replace` | boolean | no |  |  | Replace an existing destination only when explicitly requested with save. Value form: boolean; example: --replace. |
| `--save` | string | no |  |  | Save the whole original document to an explicit file or existing folder. Value form: string; example: --save article-output. |
| `--variant` | string | no |  |  | Explicit checked protein substitution. Value form: string; example: --variant p.V600E. |
| `input` (position 1) | string | yes |  |  | A PubMed ID such as 39214094, a PMC ID such as PMC5606870, or a Europe PMC preprint ID such as PPR1295425.<br />Form: INPUT; not --input. |

## Examples

```sh
biomcp article text PMC5606870 --find AXIN2
```

```sh
biomcp article text PMC5606870 --part 1
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.article-cards/12`](/schemas/article-cards.json), [`biomcp.article-text/10`](/schemas/article-text-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
