---
title: biomcp get article
head:
  - tag: title
    content: biomcp get article command reference
description: "biomcp get article: Reads one to twenty articles by PMID, PMCID or
  DOI, and optionally sections such as the full text. See its options, limits
  and reply."
goal: Look up the arguments, sections and examples of biomcp get article.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get article
kind: reference
verified: 2026-12-21
---

Get research article details. Sources: europepmc, icite, pmc-oa, pubmed, pubtator, semantic-scholar.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

## Usage

```text
biomcp get article [OPTIONS] <input>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--section` | array | no |  | `annotations`, `fulltext`, `supplements`, `tldr`, `citations`, `indexing`, `pdf`, `all` | Requested [section words](/concepts/progressive-disclosure/); trailing words and --section share… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section fulltext. |
| `input` (position 1) | array | yes | min 1, max 20 |  | PubMed, PMC, DOI or Europe PMC preprint IDs in order. Use spaces or commas.<br />Form: get article INPUT...; not --input. |

## Sections

Requested section words; trailing words and --section share this field.

| Section | Description |
| --- | --- |
| `annotations` | Normalized text-mined entities from PubTator3. |
| `fulltext` | Licensed PMC body outline; license_terms says what the license allows. |
| `supplements` | Supplementary files confirmed by PMC metadata. |
| `tldr` | Machine-written Semantic Scholar summary and counts. |
| `citations` | Citation counts from NIH iCite. |
| `indexing` | MeSH, keywords and author indexing from the citation. |
| `pdf` | Publisher PDF link and license terms, without downloading. |
| `all` | Every landed article section. |

## Examples

```sh
biomcp get article 33123537
```

```sh
biomcp get article PPR1295425 fulltext
```

## Reply

The reply is one JSON object. Its format is [`biomcp.article-cards/12`](/schemas/article-cards.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
