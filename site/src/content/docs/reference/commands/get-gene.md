---
title: biomcp get gene
head:
  - tag: title
    content: biomcp get gene command reference
description: "biomcp get gene: Reads one to twenty human genes, in the order you
  give, and optionally sections such as constraint or expression."
goal: Look up the arguments, sections and examples of biomcp get gene.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get gene
kind: reference
verified: 2026-12-21
---

Get gene identities and source annotations. Sources: civic, clingen, clinvar, gencc, gnomad, hgnc, hpa, mygene, oncokb, reactome, uniprot.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.

## Usage

```text
biomcp get gene [OPTIONS] <input>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--constraint-release` | string | no |  | `v4.0`, `v4.1` | Choose a gnomAD release for MANE Select. Value form: string; example: --constraint-release v4.0. |
| `--section` | array | no |  | `protein`, `civic`, `clingen`, `gencc`, `clinvar`, `constraint`, `expression`, `pathways`, `oncokb`, `all` | Requested [section words](/concepts/progressive-disclosure/), preserving caller order and repetitions… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section clingen. |
| `--section-only` | boolean | no |  |  | Keep resolved identity and constraint rows. Use with the constraint section. Value form: boolean; example: --section-only. |
| `input` (position 1) | array | yes | min 1, max 20 |  | Gene symbols or IDs in order. Use spaces or commas.<br />Form: get gene INPUT...; not --input. |

## Sections

Requested section words, preserving caller order and repetitions.
Trailing section words select sections. Use --section WORD to keep inputs that equal a section word as inputs.
A later word near a section name, or naming another record's section, is refused; give such an ID first or use --section.

| Section | Description |
| --- | --- |
| `protein` | Reviewed human proteins. |
| `civic` | CIViC gene curation. |
| `clingen` | ClinGen validity and dosage. |
| `gencc` | GenCC submitter assessments. |
| `clinvar` | ClinVar germline classification counts. |
| `constraint` | Population constraint metrics. |
| `expression` | Human Protein Atlas expression. |
| `pathways` | Human Reactome pathways. |
| `oncokb` | Keyed OncoKB annotations. |
| `all` | Every landed section. |

## Examples

```sh
biomcp get gene KRAS
```

```sh
biomcp get gene BRAF
```

## Reply

The reply is one JSON object. Its format is [`biomcp.gene-cards/16`](/schemas/gene-cards.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
