---
title: biomcp article pdf
head:
  - tag: title
    content: biomcp article pdf command reference
description: "biomcp article pdf: Downloads an article's PDF from its publisher
  to a file you name. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp article pdf.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article pdf
kind: reference
verified: 2026-12-21
---

Save a research article PDF. Sources: semantic-scholar.
Options apply to every listed source unless noted.

## Usage

```text
biomcp article pdf [OPTIONS] --save <save> <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--replace` | boolean | no |  |  | Replace an existing file only when explicitly requested. Value form: boolean; example: --replace. |
| `--save` | string | yes |  |  | Destination file or existing folder. Value form: string; example: --save owned.pdf. |
| `input` (position 1) | string | yes |  |  | A PubMed ID such as 39214094, a PMC ID such as PMC5606870, a DOI such as 10.64898/2026.09.05.749365, or a Europe PMC preprint ID such as PPR1295425.<br />Form: INPUT; not --input. |

## Examples

```sh
biomcp article pdf 41351423 --save owned.pdf --replace
```

```sh
biomcp article pdf 41351423 --save second.pdf --replace
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-pdf/8`](/schemas/article-pdf-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
