---
title: Reply of biomcp search adverse-event (biomcp.vaers-summary/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search
  adverse-event: the fields of schema biomcp.vaers-summary/6."
goal: "Parse the biomcp.vaers-summary/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.vaers-summary/6
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search adverse-event`](/reference/commands/search-adverse-event/) replies with `schema` set to `biomcp.vaers-summary/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.vaers-summary/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_VaersSummary](#reply_vaerssummary). `query` holds [Reply_AdverseEventSearch](/reference/schemas/types/#reply_adverseeventsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_VaersSummary

One CDC WONDER summary table record, with BioMCP's reading boundary.

| Field | Type | Meaning |
| --- | --- | --- |
| `dataset` | map of string | Attributes of the dataset, including the date its data are processed through. |
| `footer` | [Reply_VaersRow](#reply_vaersrow) | Whole footer row as the publisher gives it, never a sum computed by a consumer. |
| `grouping` | map of string | Attributes of the variable the rows are grouped by. |
| `interpretation` | string | Reviewed interpretation boundary. |
| `measure_metadata` | list of map of string | Attributes of the measures selected for this table, without any denominator. Optional. |
| `measures` | list of map of string | Definitions of the table's measures, including their publisher names and codes. Optional. |
| `notices` | list of [Reply_VaersNotice](#reply_vaersnotice) | Messages, footnotes and caveats the publisher attached, in order. Optional. |
| `report_total` | string | Number of reports the table covers, as the publisher's message states it. |
| `rows` | list of [Reply_VaersRow](#reply_vaersrow) | [Native](/concepts/glossary/#native) row order, or the whole table ordered by native count with --sort reports, with local paging. Optional. |
| `scope` | [Reply_VaersScope](#reply_vaersscope) | The fixed State / Territory selection the table covers. |
| `vaccine` | map of string | Attributes of the selected vaccine, including its publisher code and label. |

### Other types in this reply

3 more types appear only in this reply: [Reply_VaersNotice](#reply_vaersnotice), [Reply_VaersRow](#reply_vaersrow), [Reply_VaersScope](#reply_vaersscope). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_VaersNotice

One message, footnote or caveat the publisher attached to the table.

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | string | Where the publisher placed the text, such as `message`, `footnotes` or `caveats`. |
| `text` | string | Original publisher text, including embedded markup. |

### Reply_VaersRow

One whole table row: its label cell, its Events Reported cell and its Percent cell.

| Field | Type | Meaning |
| --- | --- | --- |
| `label` | map of string | Label cell naming the row's group, such as a symptom or an age band; no code is invented when absent. |
| `percent` | map of string | Percent cell: percent of the table's report total as the publisher gives it; a footer may exceed one hundred. |
| `reports` | map of string | Events Reported cell; in the footer it counts occurrences, separate from the report total, and suppressed or displayed-total text stays unchanged. |

### Reply_VaersScope

The fixed geographic selection a table covers.

| Field | Type | Meaning |
| --- | --- | --- |
| `value` | map of string | Attributes of the selected geographic value, including its own catalog label. |
| `variable` | map of string | Attributes of the geographic variable, including its publisher name and code. |

</details>

## Next

[`biomcp search adverse-event`](/reference/commands/search-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
