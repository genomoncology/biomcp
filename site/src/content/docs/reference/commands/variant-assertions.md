---
title: biomcp variant assertions
head:
  - tag: title
    content: biomcp variant assertions command reference
description: "biomcp variant assertions: Lists the assertions one source makes
  about a variant, a page at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp variant assertions.
reader: A BioMCP user or agent checking one command
sidebar:
  label: variant assertions
kind: reference
verified: 2026-12-21
---

Get genetic variant assertions from ClinVar or ClinGen. Sources: clinvar, erepo.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp variant assertions [OPTIONS] --source <source> <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--assertion` | string | no |  |  | Source assertion accession or document ID. Value form: string; example: --assertion SCV000893740. |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Identity lookup assembly; omitted uses the shared GRCh38 default. Value form: string; example: --build GRCh37. |
| `--kind` | string | no |  | `vcv`, `rcv`, `scv` | ClinVar record kind to keep: vcv, rcv or scv (one row per submission per classification area); the total counts only that kind. Only with --source clinvar. Value form: string; example: --kind scv. |
| `--limit` | integer | no | min 1, max 200 |  | Assertions per page; omitted uses the source default. Value form: integer; example: --limit 50. |
| `--offset` | integer | no | min 0 |  | Assertions to skip in source order. Value form: integer; example: --offset 50. |
| `--source` | string | yes |  | `clinvar`, `erepo` | One source assertion source; shared identity conversion precedes source access when needed. Value form: string; example: --source clinvar. |
| `--version` | string | no |  |  | VCV archive or ERepo document version; RCV/SCV selectors match a returned source version. Value form: string; example: --version 1.0.0. |
| `input` (position 1) | string | yes |  |  | Supported variant ID; resolves one ClinVar Variation ID or ERepo CAid through the shared resolver.<br />Form: variant assertions INPUT; not --input. |

## Sources

`--source` picks the source to ask: [clinvar](/sources/clinvar/), [erepo](/sources/clingen-erepo/).

## Examples

```sh
biomcp variant assertions clinvar:13961 --source clinvar
```

```sh
biomcp variant assertions CA000434 --source erepo
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-assertions/12`](/schemas/variant-assertions-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
