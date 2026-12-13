---
title: biomcp search study
description: "The BioMCP 1.0.0 command biomcp search study: Finds cBioPortal
  studies by text in a downloaded copy of the study list."
goal: Look up the arguments, sections and examples of biomcp search study.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search study
kind: reference
verified: 2026-12-13
---

Search cancer genomics studies in cBioPortal. Sources: cbioportal.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search study [OPTIONS] [text]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--cancer-type` | string | no |  |  | Exact cBioPortal cancer-type code; no OncoTree conversion. Value form: string; example: --cancer-type mixed. |
| `--limit` | integer | no | min 1, max 200 |  | Maximum headers per page. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Zero-based offset in the checked snapshot. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Opaque continuation retaining the catalog revision and selectors. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `text` (position 1) | string | no |  |  | Exact study ID, name or description text, without synonyms or typo repair.<br />Form: search study TEXT; not --text. |

## Examples

```sh
biomcp search study Atlas
```

```sh
biomcp search study --cancer-type mixed --limit 1
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.study-page/7`](/reference/schemas/biomcp-study-page-7/), whose page lists its fields.

## Next

The [study guide](/user-guide/study/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
