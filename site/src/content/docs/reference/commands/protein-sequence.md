---
title: biomcp protein sequence
head:
  - tag: title
    content: biomcp protein sequence command reference
description: "biomcp protein sequence: Prints the whole amino-acid sequence of
  one UniProt protein or isoform. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp protein sequence.
reader: A BioMCP user or agent checking one command
sidebar:
  label: protein sequence
kind: reference
verified: 2026-12-21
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

The reply is one JSON object. Its format is [`biomcp.protein-sequence/6`](/schemas/protein-sequence.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
