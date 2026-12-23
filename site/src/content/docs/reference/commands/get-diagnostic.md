---
title: biomcp get diagnostic
head:
  - tag: title
    content: biomcp get diagnostic command reference
description: "biomcp get diagnostic: Reads one diagnostic test record, and
  optionally one section such as its genes or conditions. See its options,
  limits and reply."
goal: Look up the arguments, sections and examples of biomcp get diagnostic.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get diagnostic
kind: reference
verified: 2026-12-21
---

Get diagnostic test or device details. Sources: fda-510k, fda-device-recall, fda-pma, gtr, who-ivd.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get diagnostic [OPTIONS] --source <source> <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--bundle-revision` | string | no |  |  | Immutable stored [bundle](/concepts/glossary/#bundle) revision retained by a continuation. Value form: string; example: --bundle-revision &lt;bundle-revision&gt; (syntax; replace the placeholder with your retained value). |
| `--find` | string | no |  |  | PMA summary: case-insensitive exact text to find; section offset then counts passages. Value form: string; example: --find 'PBLAC score of ≥ 150 for 3 months prior to study enrollment; OR PBLAC score ≥ 150 for one month'. |
| `--section-limit` | integer | no | min 1, max 200 |  | Maximum source rows; omitted means five rows, or one regulatory fragment. Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Zero-based source row or fragment offset. Value form: integer; example: --section-offset 9. |
| `--source` | string | yes |  | `gtr`, `who-ivd`, `fda-pma`, `fda-510k`, `fda-device-recall` | Explicit source: GTR accession with optional version, WHO Product ID, PMA P number,<br />510(k) K or De Novo DEN number or device recall Z-NNNN-YYYY or Z-NNNN-YY. Value form: string; example: --source gtr. |
| `--supplement` | string | no |  |  | Exact source PMA supplement; absent selects the base row. Value form: string; example: --supplement S020. |
| `id` (position 1) | string | yes |  |  | Source identity. Omit the GTR version to look up the current version.<br />Form: get diagnostic ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `genes`, `conditions`, `methods`, `summary`, `regulatory`, `supplements` | GTR: genes, conditions, methods. PMA: regulatory,… (full rule with the sections).<br />Form: get diagnostic ID SECTION; not --section. |

## Sections

GTR: genes, conditions, methods. PMA: regulatory, supplements, summary.
WHO, 510(k) and device recalls have no sections; omit for the card.

| Section | Description |
| --- | --- |
| `genes` | GTR source gene rows; five per page. |
| `conditions` | GTR source condition rows; five per page. |
| `methods` | GTR source method entries; five per page. |
| `summary` | FDA SSED PDF text: 25 MiB, 100 pages and 6144 escaped bytes per fragment; scans without text are explicit. |
| `regulatory` | Selected PMA submission statement; one fragment per page. |
| `supplements` | PMA base application supplement headers; five per page. |

## Sources

`--source` picks the source to ask: [gtr](/sources/gtr/), [who-ivd](/sources/who-ivd/), [fda-pma](/sources/fda-pma/), [fda-510k](/sources/fda-510k/), [fda-device-recall](/sources/fda-device-recall/).

## Examples

```sh
biomcp get diagnostic 0466-046-00 --source who-ivd
```

```sh
biomcp sync gtr
```

```sh
biomcp get diagnostic GTR000006692.3 --source gtr methods --section-limit 2
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.diagnostic-card/6`](/schemas/diagnostic-card.json), [`biomcp.diagnostic-conditions/7`](/schemas/diagnostic-conditions.json), [`biomcp.diagnostic-genes/7`](/schemas/diagnostic-genes.json), [`biomcp.diagnostic-methods/5`](/schemas/diagnostic-methods.json), [`biomcp.diagnostic-regulatory/4`](/schemas/diagnostic-regulatory.json), [`biomcp.diagnostic-summary/2`](/schemas/diagnostic-summary.json), [`biomcp.diagnostic-supplements/4`](/schemas/diagnostic-supplements.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Companion diagnostics](/how-to/companion-diagnostics/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
