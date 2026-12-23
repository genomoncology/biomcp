---
title: biomcp search biomarker
head:
  - tag: title
    content: biomcp search biomarker command reference
description: "biomcp search biomarker: Search NCI biomarker concepts by name or
  synonym. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search biomarker.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search biomarker
kind: reference
verified: 2026-12-21
---

Search NCI biomarker concepts by name or synonym. Sources: nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search biomarker [OPTIONS] --source <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 50 |  | Maximum headers per local page. Value form: integer; example: --limit 5. |
| `--name` | string | no |  |  | Source partial name or synonym search. Value form: string; example: --name PD-L1. |
| `--offset` | integer | no | min 0 |  | Offset within the complete retained observation. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Snapshot identity retained by continuation commands. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--source` | string | yes |  | `nci` | Explicit keyed NCI source. Value form: string; example: --source nci. |

## Sources

`--source` picks the source to ask: [nci](/sources/nci/).

## Examples

```sh
biomcp search biomarker --source nci --name PD-L1
```

## Reply

The reply is one JSON object. Its format is [`biomcp.biomarker-page/6`](/schemas/biomarker-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[NCI](/sources/nci/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
