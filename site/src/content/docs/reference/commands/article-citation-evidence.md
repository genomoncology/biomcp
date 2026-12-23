---
title: biomcp article citation-evidence
head:
  - tag: title
    content: biomcp article citation-evidence command reference
description: "biomcp article citation-evidence: Shows where and how one article
  cites another, with the citing passage when the full text is open."
goal: Look up the arguments, sections and examples of biomcp article
  citation-evidence.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article citation-evidence
kind: reference
verified: 2026-12-21
---

Get research article citation evidence. Sources: pmc-oa, pubmed, semantic-scholar.
Options apply to every listed source unless noted.
Paging: --offset.

## Usage

```text
biomcp article citation-evidence [OPTIONS] <citing> <cited>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--fulltext` | boolean | no |  |  | Include the citing paper's own explicit reference paragraphs. Value form: boolean; example: --fulltext. |
| `--offset` | integer | no | min 0 |  | Context fragment position returned by the advancing step. Value form: integer; example: --offset 0. |
| `--paragraph-offset` | integer | no | min 0 |  | Full-text fragment position returned by the advancing step. Value form: integer; example: --paragraph-offset 0. |
| `--pool` | string | no |  |  | Stored checked source scan and original hit positions. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `citing` (position 1) | string | yes |  |  | Citing PMID, PMC identity or DOI.<br />Form: CITING CITED; not --citing. |
| `cited` (position 2) | string | yes |  |  | Cited PMID, PMC identity or DOI.<br />Form: CITING CITED; not --cited. |

## Examples

```sh
biomcp article citation-evidence 33123537 17611497
```

```sh
biomcp article citation-evidence 33123537 17611497 --fulltext
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-evidence/8`](/schemas/article-evidence-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
