---
title: biomcp variant recurrence
head:
  - tag: title
    content: biomcp variant recurrence command reference
description: "biomcp variant recurrence: Counts the samples that carry one
  variant in one cBioPortal study. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp variant recurrence.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant recurrence
kind: reference
verified: 2026-12-21
---

Get genetic variant observations in a cohort. Sources: cbioportal.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --page.

## Usage

```text
biomcp variant recurrence [OPTIONS] --gene <gene> --profile <profile> --sample-set <sample_set> --source <source> --study <study> <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Identity lookup assembly; omitted uses the shared GRCh38 default. Value form: string; example: --build GRCh37. |
| `--gene` | string | yes |  |  | HGNC symbol resolved to the source's Entrez gene identifier. Value form: string; example: --gene BRAF. |
| `--limit` | integer | no | min 1, max 5000 |  | Source mutation rows per page, including excluded alleles. Value form: integer; example: --limit 3. |
| `--page` | integer | no | min 0 |  | Zero-based source page. Value form: integer; example: --page 0. |
| `--profile` | string | yes |  |  | Explicit mutation molecular profile. Value form: string; example: --profile msk_impact_2017_mutations. |
| `--sample-set` | string | yes |  |  | Explicit sample list; selected size is never an allele denominator. Value form: string; example: --sample-set msk_impact_2017_all. |
| `--source` | string | yes |  | `cbioportal` | Explicit cohort source. Value form: string; example: --source cbioportal. |
| `--study` | string | yes |  |  | Explicit study; there is no default cohort. Value form: string; example: --study msk_impact_2017. |
| `input` (position 1) | string | yes |  |  | Variant identity resolving to one unique source-qualified genomic replacement with nonempty reference and alternate alleles (pure insertions and deletions are unavailable).<br />Form: variant recurrence INPUT; not --input. |

## Sources

`--source` picks the source to ask: [cbioportal](/sources/cbioportal/).

## Examples

```sh
biomcp variant recurrence 'NC_000007.13:g.140494253G>A' --source cbioportal \
  --gene BRAF --study msk_impact_2017 --profile msk_impact_2017_mutations \
  --sample-set msk_impact_2017_all --limit 3
```

```sh
biomcp variant recurrence 'NC_000007.13:g.140494253G>A' --source cbioportal \
  --gene BRAF --study msk_impact_2017 --profile msk_impact_2017_mutations \
  --sample-set msk_impact_2017_all --limit 3 --page 0
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-recurrence/14`](/schemas/variant-recurrence.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
