---
title: biomcp trial document
head:
  - tag: title
    content: biomcp trial document command reference
description: "biomcp trial document: Reads, searches or saves one document
  posted with a ClinicalTrials.gov trial. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp trial document.
reader: A BioMCP user or agent checking one command
sidebar:
  label: trial document
kind: reference
verified: 2026-12-21
---

Read a trial PDF. Sources: ctgov.
Paging: --offset = --section-offset.

## Usage

```text
biomcp trial document [OPTIONS] <input> <file>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--find` | string | no |  |  | Find a phrase, ignoring case. Value form: string; try race. |
| `--page-start` | integer | no | min 1 |  | First PDF page (default 1). Value form: integer; try 301. |
| `--replace` | boolean | no |  |  | Overwrite. Value form: boolean. |
| `--save` | string | no |  |  | Save to a file or folder. Value form: string; try protocol.pdf. |
| `--section-offset` | integer | no | min 0 |  | Part or hit offset from 0. Value form: integer; try 0. |
| `input` (position 1) | string | yes |  |  | NCT ID. |
| `file` (position 2) | string | yes |  |  | Listed PDF name. |

## Examples

```sh
biomcp trial document NCT04303780 SAP_001.pdf --save protocol.pdf --replace
```

```sh
biomcp trial document NCT04303780 SAP_001.pdf --save analysis.pdf --replace
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.trial-document-text/2`](/schemas/trial-document-read-result.json), [`biomcp.trial-document/9`](/schemas/trial-document-result.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Find clinical trials](/how-to/find-trials/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
