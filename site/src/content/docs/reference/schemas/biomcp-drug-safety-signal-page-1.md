---
title: Reply of biomcp search drug (biomcp.drug-safety-signal-page/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-safety-signal-page/1."
goal: "Parse the biomcp.drug-safety-signal-page/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-safety-signal-page/1
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-safety-signal-page/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-safety-signal-page/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugSafetySignalPage](#reply_drugsafetysignalpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugSafetySignalPage

A page of matches from FDA's quarterly reports.

| Field | Type | Meaning |
| --- | --- | --- |
| `caution` | string | FDA's statement on the meaning of a listing: appearing on a report is not a finding of<br />risk or causation. |
| `items` | list of [Reply_DrugSafetySignal](#reply_drugsafetysignal) | Matching rows. Optional. |
| `seed_date` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | When the shipped tables were collected, if used. Optional. |
| `total` | integer (uint64) | Number of matching rows. |
| `unread_quarter_ids` | list of string | FDA-listed quarters whose tables could not be read, as Q1–Q4 and year. Optional. |
| `unread_quarters` | integer (uint32) | Listed reports that could not be read. |

### Other types in this reply

One more type appear only in this reply: [Reply_DrugSafetySignal](#reply_drugsafetysignal). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_DrugSafetySignal

One row of FDA's quarterly potential signals of serious risks or new safety information.

| Field | Type | Meaning |
| --- | --- | --- |
| `additional_information` | string | FDA's additional information and follow-up. |
| `product` | [Reply_Text](/reference/schemas/types/#reply_text) | Product or product class as FDA names it. |
| `quarter` | [Reply_Text](/reference/schemas/types/#reply_text) | Quarter as labeled by FDA. |
| `signal` | [Reply_Text](/reference/schemas/types/#reply_text) | FDA's potential signal or new safety information. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) | FDA's quarterly report address. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
