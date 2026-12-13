---
title: biomcp get author
description: "The BioMCP 1.0.0 command biomcp get author: Reads author records
  by their Semantic Scholar or ORCID ID, in the order you give."
goal: Look up the arguments, sections and examples of biomcp get author.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get author
kind: reference
verified: 2026-12-13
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

The reply is one JSON object. Its schema is [`biomcp.author-card/8`](/reference/schemas/biomcp-author-card-8/), whose page lists its fields.

## Next

The [author guide](/user-guide/author/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
