---
title: biomcp search variant
head:
  - tag: title
    content: biomcp search variant command reference
description: "biomcp search variant: Finds variants by gene, protein change,
  region or another single selector. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search variant.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search variant
kind: reference
verified: 2026-12-21
---

Search genetic variants by gene, change or region. Sources: clinvar, myvariant.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search variant [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | MyVariant assembly. Default GRCh38. Required for regions. Value form: string; example: --build GRCh37. |
| `--classification` | string | no |  |  | ClinVar germline classification property, such as pathogenic or uncertain significance. Requires --source clinvar. Value form: string; example: --classification pathogenic. |
| `--coding` | string | no |  |  | Coding HGVS change searched literally in ClinVar with --gene, without choosing a transcript; --source clinvar is optional. Value form: string; example: --coding 'c.3028G&gt;A'. |
| `--condition` | string | no |  |  | Exact MyVariant clinvar.rcv.conditions.name phrase; source text is not a local diagnosis. Requires a declared protein or region selector. Value form: string; example: --condition 'Carcinoma of colon (CRC)'. |
| `--gene` | string | no |  |  | Gene symbol for a change selector or a ClinVar gene listing. Value form: string; example: --gene EGFR. |
| `--has` | string | no |  | `clinvar` | Require the selected component's identifier field. Only source-proven mappings are offered. Value form: string; example: --has clinvar. |
| `--limit` | integer | no | min 1, max 100 |  | Source candidates per page, default 10, maximum 100; all candidates remain candidates. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0, max 9999 |  | Source offset within this command's bounded result window; larger source totals remain visible. Value form: integer; example: --offset 1. |
| `--protein` | string | no |  |  | Explicit substitution or synonymous change using checked amino-acid codes. Value form: string; example: --protein L858R. |
| `--query` | string | no |  |  | Gene and protein shorthand such as BRAF V600E. With --source myvariant this is raw MyVariant text, passed and echoed unchanged when component policy allows. Value form: string; example: --query "_id:\"chr10\\:g.121580919del\"". |
| `--region` | string | no |  |  | Exact one-based inclusive MyVariant region, such as chr7:55259500-55259600; requires --build. Value form: string; example: --region chr7:140453136-140453136. |
| `--review-status` | string | no |  |  | Published review status phrase. ClinVar uses its source index; MyVariant requires a protein or region selector. Value form: string; example: --review-status 'no assertion criteria provided'. |
| `--source` | string | no |  | `myvariant`, `clinvar` | Use clinvar with --gene to list VCVs (or with --coding). Use myvariant for raw queries. Value form: string; example: --source myvariant. |

## Sources

`--source` picks the source to ask: [myvariant](/sources/myvariant/), [clinvar](/sources/clinvar/).

## Examples

```sh
biomcp search variant --gene EGFR --protein L858R --build GRCh37 --limit 1 \
  --offset 1
```

```sh
biomcp search variant --gene CHEK2 --protein Arg117Gly --build GRCh37
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-page/20`](/schemas/variant-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
