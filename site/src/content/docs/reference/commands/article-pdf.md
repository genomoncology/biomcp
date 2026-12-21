---
title: biomcp article pdf
description: "The BioMCP 1.0.0 command biomcp article pdf: Downloads an
  article's PDF from its publisher to a file you name."
goal: Look up the arguments, sections and examples of biomcp article pdf.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article pdf
kind: reference
verified: 2026-12-10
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

The reply is one JSON object. Its schema is [`biomcp.article-pdf/8`](/reference/schemas/biomcp-article-pdf-8/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
