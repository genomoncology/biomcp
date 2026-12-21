---
title: biomcp protein complex-members
description: "The BioMCP 1.0.0 command biomcp protein complex-members: Lists the
  members of one Complex Portal complex that holds the protein, five at a time."
goal: Look up the arguments, sections and examples of biomcp protein complex-members.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein complex-members
kind: reference
verified: 2026-12-04
---

Members of human complexes. Sources: complex-portal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp protein complex-members [OPTIONS] --complex <complex> <accession>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--complex` | string | yes |  |  | Exact complex whose source participants contain the anchor. Value form: string; example: --complex=CPX-715. |
| `--limit` | integer | no | min 1, max 200 |  | Five rows by default, at most 200. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Source or retained page offset. Value form: integer; example: --offset=1. |
| `--pool` | string | no |  |  | Retained collection identity. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `accession` (position 1) | string | yes |  |  | Exact source protein sequence identity.<br />Form: ACCESSION; not --accession. |

## Examples

```sh
biomcp protein complex-members P38398 --complex=CPX-715 --offset=1
```

```sh
biomcp protein complex-members P38398 --complex CPX-715 --limit 1 --offset 1
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.protein-complex-members/5`](/reference/schemas/biomcp-protein-complex-members-5/), whose page lists its fields.

## Next

The [protein guide](/user-guide/protein/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
