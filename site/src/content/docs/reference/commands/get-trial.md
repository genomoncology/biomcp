---
title: biomcp get trial
head:
  - tag: title
    content: biomcp get trial command reference
description: "biomcp get trial: Reads clinical trials by registry ID and
  optionally returns sections such as eligibility or locations. See its options,
  limits and reply."
goal: Look up the arguments, sections and examples of biomcp get trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get trial
kind: reference
verified: 2026-12-21
---

Get clinical trial details. Sources: ctgov, nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get trial [OPTIONS] <input>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--distance` | string | no |  |  | Positive radius in mi or km. Needs --lat and --lon. Value form: string; example: --distance 50km. |
| `--find` | string | no |  |  | Match a title, event term or organ system in posted results, ignoring case. Value form: string; example: --find cardiac. |
| `--lat` | string | no |  |  | Latitude in degrees. With --lon, sort locations by straight-line miles and default to that section. Value form: string; example: --lat 39.96. |
| `--limit` | integer | no | min 1, max 200 |  | Up to 200 records per page. Sections other than locations also have byte limits. Value form: integer; example: --limit 1. |
| `--lon` | string | no |  |  | Longitude in degrees. Value form: string; example: --lon -83.00. |
| `--offset` | integer | no | min 0 |  | Skip characters in eligibility or NCI summary, records elsewhere. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Stored record from a continuation. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--record-type` | string | no |  | `outcome`, `participant-flow`, `flow-group`, `flow-period`, `baseline`, `baseline-group`, `baseline-measure`, `adverse-events`, `adverse-event-group`, `serious-event`, `other-event` | Keep this record type in posted results before paging. Value form: string; example: --record-type serious-event. |
| `--section` | array | no |  | `eligibility`, `outcomes`, `results`, `flow`, `baseline`, `arms`, `locations`, `contacts`, `references`, `documents`, `all`, `diseases`, `summary` | Optional intact source sections. Default cards only; diseases… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section outcomes. |
| `--source` | string | no |  | `ctgov`, `nci` | Defaults to ClinicalTrials.gov. No fallback. Value form: string; example: --source nci. |
| `--state` | string | no |  |  | Registry state label, ignoring ASCII case. Value form: string; example: --state ohio. |
| `--status` | string | no |  | `NOT_YET_RECRUITING`, `RECRUITING`, `ENROLLING_BY_INVITATION`, `ACTIVE_NOT_RECRUITING`, `SUSPENDED`, `TERMINATED`, `COMPLETED`, `WITHDRAWN`, `AVAILABLE` | Site status, such as RECRUITING. Value form: string; example: --status RECRUITING. |
| `input` (position 1) | array | yes | min 1, max 20 |  | 1–20 NCT IDs. Space or comma.<br />Form: get trial INPUT...; not --input. |

## Sections

Optional intact source sections. Default cards only; diseases and summary require NCI. NCI locations, contacts, references and documents are unsupported.

| Section | Description |
| --- | --- |
| `eligibility` | Criteria and age/sex fields. |
| `outcomes` | Primary, secondary and other outcomes. |
| `results` | Posted outcomes and analyses, then flow, baseline and adverse events (ClinicalTrials.gov). |
| `flow` | Started, completed, and not completed by arm and period, with reasons (ClinicalTrials.gov). |
| `baseline` | Baseline populations, groups and measures (ClinicalTrials.gov). |
| `arms` | Arms and linked interventions. |
| `locations` | ClinicalTrials.gov sites with contacts. Count missing coordinates before radius filtering. |
| `contacts` | Central contacts and officials with roles. |
| `references` | Publication IDs and reference types. |
| `documents` | Document metadata and URLs. |
| `all` | All sections page separately. Flow and baseline stay in results. |
| `diseases` | NCI disease concepts and enrichment. |
| `summary` | NCI summary, paged by character. |

## Sources

`--source` picks the source to ask: [ctgov](/sources/clinicaltrials-gov/), [nci](/sources/nci/).

## Examples

```sh
biomcp get trial NCT04303780
```

```sh
biomcp get trial NCT04303780 documents
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.nci-trial-cards/15`](/schemas/nci-trial-cards.json), [`biomcp.trial-cards/16`](/schemas/trial-cards.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Find clinical trials](/how-to/find-trials/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.
