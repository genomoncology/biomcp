---
title: biomcp variant normalize
head:
  - tag: title
    content: biomcp variant normalize command reference
description: "biomcp variant normalize: Check and normalize an HGVS name with
  ClinGen, Mutalyzer or VariantValidator. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp variant normalize.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant normalize
kind: reference
verified: 2026-12-21
---

Normalize reference-qualified genetic variant HGVS. Sources: car, mutalyzer, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp variant normalize [OPTIONS] --hgvs <hgvs> --source <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Caller assembly; required when VariantValidator is selected. Value form: string; example: --build GRCh38. |
| `--hgvs` | string | yes |  |  | Reference-qualified HGVS, or chromosome genomic HGVS with an explicit build for CAR.<br />Checked for reference and syntax only; no full HGVS parser. After a reference<br />mismatch, VariantValidator names the gene's transcripts where the base fits. Value form: string; example: --hgvs 'NM_004333.4:c.1799T&gt;A'. |
| `--limit` | integer | no | min 1, max 50 |  | Source mapping rows per service, with typed continuation for remaining rows. Value form: integer; example: --limit 10. |
| `--offset` | integer | no | min 0 |  | Source mapping rows to skip per service. Value form: integer; example: --offset 0. |
| `--source` | string | yes |  | `car`, `mutalyzer`, `variantvalidator`, `all` | Explicit service; all preserves independent results without consensus. Value form: string; example: --source mutalyzer. |

## Sources

`--source` picks the source to ask: [car](/sources/clingen-allele-registry/), [mutalyzer](/sources/mutalyzer/), [variantvalidator](/sources/variantvalidator/).

## Examples

```sh
biomcp variant normalize --source mutalyzer --hgvs 'NM_004333.4:c.1799T>A'
```

```sh
biomcp variant normalize --source variantvalidator \
  --hgvs 'NM_004333.4:c.1799T>A' --build GRCh38
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-normalization/9`](/schemas/variant-normalization.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
