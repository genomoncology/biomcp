---
title: biomcp variant population
head:
  - tag: title
    content: biomcp variant population command reference
description: "biomcp variant population: Lists gnomAD population frequency
  details for one variant. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp variant population.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant population
kind: reference
verified: 2026-12-21
---

gnomad_r4 release 4.1.0 (GRCh38). Sources: car, gnomad, mutalyzer, myvariant, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp variant population [OPTIONS] <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Explicit source assembly when required by identity input. Value form: string; example: --build GRCh38. |
| `--detail` | boolean | no |  |  | Read source ancestry groups; overlaps stay separate. Value form: boolean; example: --detail. |
| `--limit` | integer | no | min 1, max 200 |  | Maximum rows per page. Value form: integer; example: --limit 3. |
| `--offset` | integer | no | min 0 |  | Source rows to skip. Value form: integer; example: --offset 10. |
| `--resolver` | string | no |  | `car`, `mutalyzer`, `variantvalidator` | Resolver for reference-qualified input. Value form: string; example: --resolver variantvalidator. |
| `input` (position 1) | string | yes |  |  | Exact published allele identity; ambiguous candidates must first be selected.<br />Form: variant population INPUT; not --input. |

## Examples

```sh
biomcp variant population CA123643 --detail
```

```sh
biomcp variant population CA123643 --detail --offset 10
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-population/17`](/schemas/variant-population-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
