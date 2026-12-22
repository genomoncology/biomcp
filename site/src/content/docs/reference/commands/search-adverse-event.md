---
title: biomcp search adverse-event
head:
  - tag: title
    content: biomcp search adverse-event command reference
description: "biomcp search adverse-event: Finds adverse event reports in FAERS,
  VAERS or MAUDE, five at a time. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search adverse-event.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search adverse-event
kind: reference
verified: 2026-12-21
---

Search drug, device and vaccine adverse events. Sources: faers, maude, vaers.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp search adverse-event [OPTIONS] [text] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--aggregate` | string | no |  | `reactions`, `received-year`, `received-month` | Report counts.<br />reactions: FAERS reaction-term buckets; needs MedDRA. received-year or received-month: FAERS or MAUDE reports per FDA receipt period between --received-from and --received-to, same names and filters as the search; partly covered periods are marked partial. Counts are reports, not rates or causes. Requires offset zero. Value form: string; example: --aggregate reactions. |
| `--drug` | array | no |  |  | FAERS drug names; OR.<br />FAERS: repeat --drug to OR names. Each value takes one name. Other filters AND with the name group. FAERS_QUERY_MAX_BYTES caps the escaped query at 4096 bytes. Value form: repeatable values (repeat the flag); example: --drug "synthetic\\B". |
| `--drug-role` | string | no |  | `any`, `suspect` | FAERS drug role.<br />Any (default) counts all roles, including concomitant. Suspect checks whole names on suspect entries. Narrow by receipt date. Report searches only for suspect. Value form: string; example: --drug-role suspect. |
| `--event-type` | string | no |  | `malfunction`, `injury`, `death`, `other` | MAUDE event type.<br />MAUDE report event type on source event_type: malfunction, injury, death or other. Reports with an empty or "No answer provided" event type match no value and fall outside every event-type count. Value form: string; example: --event-type malfunction. |
| `--exact-term` | boolean | no |  |  | Search typed drug names only.<br />FAERS searches other names by default. This keeps the typed names, as MAUDE and VAERS always do. Value form: boolean; example: --exact-term. |
| `--limit` | integer | no | min 1, max 100 |  | Report headers, reaction terms or VAERS rows; default five. Value form: integer; example: --limit 1. |
| `--manufacturer` | string | no |  |  | MAUDE manufacturer.<br />MAUDE manufacturer phrase on device.manufacturer_d_name. A report may list several devices; filters may match different devices. Value form: string; example: --manufacturer 'Synthetic maker'. |
| `--name-snapshot` | string | no |  |  | FAERS name snapshot.<br />Keep the returned FAERS name resolution and filters. Value form: string; example: --name-snapshot &lt;name-snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--offset` | integer | no | min 0 |  | Report row offset; counts need zero. VAERS needs its snapshot. Value form: integer; example: --offset 0. |
| `--problem` | string | no |  |  | MAUDE product problem.<br />MAUDE phrase on source product_problems. Value form: string; example: --problem 'Synthetic problem'. |
| `--product-code` | array | no |  |  | MAUDE product codes; OR.<br />MAUDE exact source device.device_report_product_code; repeated codes join with OR. Value form: repeatable values (repeat the flag); example: --product-code ABC. |
| `--reaction` | string | no |  |  | FAERS MedDRA phrase.<br />FAERS MedDRA term phrase match, not exact equality. Value form: string; example: --reaction 'synthetic reaction'. |
| `--received-from` | string | no |  |  | First date, YYYY-MM[-DD].<br />Inclusive FAERS or MAUDE FDA receipt lower bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year starts on its first day. Value form: string; example: --received-from 2024-01-01. |
| `--received-to` | string | no |  |  | Last date, YYYY-MM[-DD].<br />Inclusive FAERS or MAUDE FDA receipt upper bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year ends on its last day. Value form: string; example: --received-to 2024-12-31. |
| `--serious` | string | no |  | `any`, `death`, `hospitalization`, `lifethreatening`, `disabling`, `congenital-anomaly`, `other` | FAERS seriousness flag.<br />FAERS report flag: any uses the source seriousness flag; the specific flags can overlap. Never a reaction outcome. Value form: string; example: --serious death. |
| `--snapshot` | string | no |  |  | VAERS snapshot.<br />Retained VAERS table for source-free continuation. Value form: string; example: --snapshot &lt;snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--sort` | string | no |  | `reports` | VAERS order.<br />reports sorts the whole table by decreasing event count, preserving source order for ties. Default: source order (alphabetical for symptoms). Value form: string; example: --sort reports; only with --source vaers. |
| `--source` | string | no |  | `faers`, `maude`, `vaers` | Source; default FAERS.<br />VAERS requires an exact supported vaccine name. Value form: string; example: --source faers. |
| `text` (position 1) | string | no |  |  | Drug, device or vaccine.<br />FAERS drug name, searched with the drug's other names unless --exact-term; MAUDE device phrase or exact supported VAERS vaccine, both searched as typed.<br />Form: search adverse-event TEXT SECTION; not --text. |
| `section` (position 2) | string | no |  | `symptoms`, `seriousness`, `age` | VAERS table.<br />Form: search adverse-event TEXT SECTION; not --section. |

## Sections

Independent VAERS table; omitted means reported symptoms.

| Section | Description |
| --- | --- |
| `symptoms` | Source reported symptom rows. |
| `seriousness` | Reports classified by source seriousness. |
| `age` | Source age groups. |

## Sources

`--source` picks the source to ask: [faers](/sources/faers/), [maude](/sources/maude/), [vaers](/sources/vaers/).

## Examples

```sh
biomcp search adverse-event pembrolizumab
```

```sh
biomcp search adverse-event pembrolizumab --received-from 2024-01-01 \
  --received-to 2024-12-31
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.adverse-event-page/9`](/schemas/adverse-event-page.json), [`biomcp.vaers-summary/6`](/schemas/vaers-summary.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Safety reports](/drugs-and-safety/adverse-events/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
