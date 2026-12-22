---
title: biomcp article supplement
head:
  - tag: title
    content: biomcp article supplement command reference
description: "biomcp article supplement: Reads one supplementary file of an
  article, or the rows of it that match a search, or saves the file."
goal: Look up the arguments, sections and examples of biomcp article supplement.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article supplement
kind: reference
verified: 2026-12-21
---

Read a research article supplementary file. Sources: pmc-oa, pubmed.
Options apply to every listed source unless noted.
Paging: --offset.

## Usage

```text
biomcp article supplement [OPTIONS] <input> <file>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--find` | string | no |  |  | Exact case-insensitive needle. Value form: string; example: --find F1761I. |
| `--offset` | integer | no | min 0 |  | Matching-row or text-fragment offset. Value form: integer; example: --offset 3. |
| `--replace` | boolean | no |  |  | Replace an existing destination only when explicitly requested with save. Value form: boolean; example: --replace. |
| `--rows` | string | no |  |  | Inclusive original row range. Value form: string; example: --rows 84-86. |
| `--save` | string | no |  |  | Save the whole original document to an explicit file or existing folder. Value form: string; example: --save article-output. |
| `--sheet` | string | no |  |  | Sheet name for row selection. Value form: string; example: --sheet ST2. |
| `--variant` | string | no |  |  | Explicit protein substitution. Value form: string; example: --variant P245S. |
| `input` (position 1) | string | yes |  |  | A PubMed ID such as 39214094 or a PMC ID such as PMC5606870.<br />Form: INPUT FILE; not --input. |
| `file` (position 2) | string | yes |  |  | Exact file name from the supplements section.<br />Form: INPUT FILE; not --file. |

## Examples

```sh
biomcp article supplement 28944238 MGG3-5-553-s002.xlsx
```

```sh
biomcp article supplement 28944238 MGG3-5-553-s002.xlsx --variant P245S
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-supplement/9`](/schemas/article-supplement-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
