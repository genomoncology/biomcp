---
title: biomcp get author
head:
  - tag: title
    content: biomcp get author command reference
description: "biomcp get author: Reads author records by their Semantic Scholar
  or ORCID ID, in the order you give. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp get author.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get author
kind: reference
verified: 2026-12-21
---

Get research author details. Sources: orcid, semantic-scholar.

## Usage

```text
biomcp get author [OPTIONS] <ids>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `ids` (position 1) | array | yes | min 1, max 20 |  | One or more exact qualified IDs.<br />Form: get author IDS...; not --ids. |

## Examples

```sh
biomcp help get author
```

## Reply

The reply is one JSON object. Its format is [`biomcp.author-card/8`](/schemas/author-card.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Search and read biomedical literature](/how-to/find-articles/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
