---
title: biomcp author papers
head:
  - tag: title
    content: biomcp author papers command reference
description: "biomcp author papers: Lists the papers of one author record from
  Semantic Scholar or ORCID, a page at a time. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp author papers.
reader: A BioMCP user or agent checking one command
sidebar:
  label: author papers
kind: reference
verified: 2026-12-21
---

List an author's research papers. Sources: orcid, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp author papers [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--full` | boolean | no |  |  | Legacy alias for details; normalized on construction. Value form: boolean; example: --full. |
| `--limit` | integer | no | min 1, max 25 |  | Bounded row count. Value form: integer; example: --limit 5. |
| `--offset` | integer | no | min 0 |  | Source or retained collection offset. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Exact qualified source record.<br />Form: author papers ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `details` | Detailed disclosure when requested… (full rule with the sections).<br />Form: author papers ID SECTION; not --section. |

## Sections

Detailed disclosure when requested.

| Section | Description |
| --- | --- |
| `details` | Source detailed metadata for the same paper window. |

## Examples

```sh
biomcp help author papers
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.author-paper-details/8`](/schemas/author-paper-details.json), [`biomcp.author-papers/7`](/schemas/author-papers.json), [`biomcp.orcid-works/10`](/schemas/orcid-works.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
