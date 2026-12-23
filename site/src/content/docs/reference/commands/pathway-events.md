---
title: biomcp pathway events
head:
  - tag: title
    content: biomcp pathway events command reference
description: "biomcp pathway events: Lists the events, such as reactions, of one
  Reactome pathway. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp pathway events.
reader: A BioMCP user or agent checking one command
sidebar:
  label: pathway events
kind: reference
verified: 2026-12-21
---

List events within a biological pathway. Sources: reactome.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp pathway events [OPTIONS] <id>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 200 |  | Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50. |
| `--offset` | integer | no | min 0 |  | Offset within the retained selected relation. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Immutable relation snapshot. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Human Reactome pathway ID (R-HSA-…).<br />Form: pathway events ID; not --id. |

## Examples

```sh
biomcp pathway events R-HSA-5673001
```

```sh
biomcp pathway events R-HSA-5673001 --limit 50
```

## Reply

The reply is one JSON object. Its format is [`biomcp.pathway-events/8`](/schemas/pathway-events.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
