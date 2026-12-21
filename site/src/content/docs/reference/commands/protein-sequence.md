---
title: biomcp protein sequence
description: "The BioMCP 1.0.0 command biomcp protein sequence: Prints the whole
  amino-acid sequence of one UniProt protein or isoform."
goal: Look up the arguments, sections and examples of biomcp protein sequence.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein sequence
kind: reference
verified: 2026-12-13
---

Get a source protein sequence. Sources: uniprot.

## Usage

```text
biomcp protein sequence [OPTIONS] <isoform>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `isoform` (position 1) | string | yes |  |  | Exact isoform or base accession; no canonical suffix is synthesized.<br />Form: ISOFORM; not --isoform. |

## Examples

```sh
biomcp protein sequence P00533
```

```sh
biomcp protein sequence P00533 --fresh
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.protein-sequence/6`](/reference/schemas/biomcp-protein-sequence-6/), whose page lists its fields.

## Next

The [protein guide](/user-guide/protein/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
