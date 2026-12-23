---
title: biomcp get protein
head:
  - tag: title
    content: biomcp get protein command reference
description: "biomcp get protein: Reads UniProt protein records by accession,
  and optionally sections such as domains or sequence. See its options, limits
  and reply."
goal: Look up the arguments, sections and examples of biomcp get protein.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get protein
kind: reference
verified: 2026-12-21
---

Get protein details and source annotations. Sources: chembl, complex-portal, hgnc, interpro, string-db, uniprot.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get protein [OPTIONS] <input>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--section` | array | no |  | `features`, `domains`, `isoforms`, `complexes`, `interactions`, `chembl`, `structures`, `function`, `diseases`, `sequence`, `all` | Select source sections or all bounded first pages; function… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section function. |
| `--section-limit` | integer | no | min 1, max 25 |  | First-page row limit; function keeps one whole source text record and does not page its paragraphs. Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Zero-based row offset when paging one protein's `chembl` mechanisms. Value form: integer; example: --section-offset 2. |
| `input` (position 1) | array | yes | min 1, max 20 |  | Accessions or gene symbols in order. Spaces or commas.<br />Form: get protein INPUT...; not --input. |

## Sections

Select source sections or all bounded first pages; function keeps one whole text record.

| Section | Description |
| --- | --- |
| `features` | Source UniProt features. |
| `domains` | Source InterPro entry matches. |
| `isoforms` | Source alternative products. |
| `complexes` | Exact human Complex Portal complex headers. |
| `interactions` | STRING partners with combined scores of 0.4 or higher. |
| `chembl` | ChEMBL human single-protein target with assay and activity totals and curated drug mechanisms. |
| `structures` | Source structure cross-reference links. |
| `function` | One whole source function text record with all source paragraphs. |
| `diseases` | UniProt disease notes, including free-text comments without a disease accession. |
| `sequence` | Direct exact-identity sequence and audit metadata. |
| `all` | Bounded first page of every named section. |

## Examples

```sh
biomcp get protein P00533 Q9UIF7 P38398-2
```

```sh
biomcp get protein EGFR
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.protein-card/14`](/schemas/protein-card.json), [`biomcp.protein-function/5`](/schemas/protein-function.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
