---
title: biomcp search organization
head:
  - tag: title
    content: biomcp search organization command reference
description: "biomcp search organization: Search clinical research
  organizations. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search organization.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search organization
kind: reference
verified: 2026-12-21
---

Search clinical research organizations. Sources: nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search organization [OPTIONS] --source <source>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--city` | string | no |  |  | Source organization city. Value form: string; example: --city Boston. |
| `--country` | string | no |  |  | Source organization country. Value form: string; example: --country 'United States'. |
| `--distance` | string | no |  |  | Positive radius with explicit mi or km units. Value form: string; example: --distance '10 mi'. |
| `--family` | string | no |  |  | Source organization family. Value form: string; example: --family 'Dana-Farber/Harvard Cancer Center'. |
| `--lat` | string | no |  |  | Radius center latitude in degrees; requires lon and distance. Value form: string; example: --lat 42.3469. |
| `--limit` | integer | no | min 1, max 50 |  | Five headers by default, at most fifty. Value form: integer; example: --limit 5. |
| `--lon` | string | no |  |  | Radius center longitude in degrees; requires lat and distance. Value form: string; example: --lon -71.1025. |
| `--name` | string | no |  |  | NCI partial organization name; names are not unique. Value form: string; example: --name Dana-Farber. |
| `--offset` | integer | no | min 0 |  | Offset within the complete retained organization snapshot. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Snapshot identity retained by continuation commands. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--postal-code` | string | no |  |  | Source postal code. Value form: string; example: --postal-code 02215. |
| `--source` | string | yes |  | `nci` | Explicit keyed NCI source. Value form: string; example: --source nci. |
| `--state` | string | no |  |  | Source state or province. Value form: string; example: --state MA. |

## Sources

`--source` picks the source to ask: [nci](/sources/nci/).

## Examples

```sh
biomcp search organization --source nci --name Dana-Farber --limit 5
```

```sh
biomcp search organization --source nci --city Boston --state MA --limit 5
```

## Reply

The reply is one JSON object. Its format is [`biomcp.organization-page/7`](/schemas/organization-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[NCI](/sources/nci/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
