---
title: biomcp article references
head:
  - tag: title
    content: biomcp article references command reference
description: "biomcp article references: Lists the papers an article cites, a
  page at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp article references.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article references
kind: reference
verified: 2026-12-21
---

List research papers referenced by an article. Sources: europepmc, icite, pubmed, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp article references [OPTIONS] <pmid>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 50 |  | Maximum papers on one page. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Number of [pool](/concepts/glossary/#pool) items to skip. Value form: integer; example: --offset 112. |
| `--pool` | string | no |  |  | Fixed snapshot from an earlier page. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--source` | string | no |  | `icite`, `semantic-scholar` | Graph source; default iCite.<br />iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order. Value form: string; example: --source semantic-scholar. |
| `pmid` (position 1) | string | yes |  |  | PMID, PMC or DOI; iCite accepts only a PMID.<br />Form: PMID; not --pmid. |

## Sources

`--source` picks the source to ask: [icite](/sources/icite/), [semantic-scholar](/sources/semantic-scholar/).

## Examples

```sh
biomcp article references 34096690
```

```sh
biomcp article references 33123537 --source semantic-scholar
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-edges/15`](/schemas/article-edge-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
