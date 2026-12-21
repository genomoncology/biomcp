---
title: biomcp get study
description: "The BioMCP 1.0.0 command biomcp get study: Reads one cBioPortal
  study, and optionally its profiles, sample lists or files."
goal: Look up the arguments, sections and examples of biomcp get study.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get study
kind: reference
verified: 2026-12-13
---

Get cancer genomics study details. Sources: cbioportal.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get study [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--gene` | string | no |  |  | HUGO symbol or Entrez ID. Required for mutations, structural-variants and cna. Value form: string; example: --gene ERBB2. |
| `--molecular-profile` | string | no |  |  | Exact profile ID. Defaults to the first of that section's kind. Value form: string; example: --molecular-profile skcm_tcga_pan_can_atlas_2018_mutations. |
| `--section-limit` | integer | no | min 1, max 200 |  | Rows per section (default 5). Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Offset in one section. Value form: integer; example: --section-offset 45. |
| `id` (position 1) | string | yes |  |  | Exact study ID.<br />Form: get study ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `profiles`, `sample-lists`, `mutations`, `structural-variants`, `samples`, `cna`, `files`, `all` | Omit for the study card… (full rule with the sections).<br />Form: get study ID SECTION; not --section. |

## Sections

Omit for the study card.

| Section | Description |
| --- | --- |
| `profiles` | Molecular profiles. |
| `sample-lists` | Sample-list metadata. |
| `mutations` | Mutation rows for one gene, using the all-cases sample list. |
| `structural-variants` | Fusions and rearrangements for one gene. |
| `samples` | Sample IDs and types. |
| `cna` | Discrete copy-number counts for one gene. |
| `files` | Repository file links. |
| `all` | First pages; mutations require a gene. |

## Examples

```sh
biomcp get study brca_tcga cna --gene ERBB2
```

```sh
biomcp get study skcm_tcga_pan_can_atlas_2018 all --gene BRAF \
  --section-limit 2
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.study-card/9`](/reference/schemas/biomcp-study-card-9/), [`biomcp.study-copy-number/1`](/reference/schemas/biomcp-study-copy-number-1/), [`biomcp.study-files/5`](/reference/schemas/biomcp-study-files-5/), [`biomcp.study-mutations/2`](/reference/schemas/biomcp-study-mutations-2/), [`biomcp.study-profiles/5`](/reference/schemas/biomcp-study-profiles-5/), [`biomcp.study-sample-lists/6`](/reference/schemas/biomcp-study-sample-lists-6/), [`biomcp.study-samples/2`](/reference/schemas/biomcp-study-samples-2/), [`biomcp.study-structural-variants/1`](/reference/schemas/biomcp-study-structural-variants-1/), whose page lists its fields.

## Next

The [study guide](/user-guide/study/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
