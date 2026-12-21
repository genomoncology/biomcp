---
title: Reply of biomcp search drug (biomcp.drug-withdrawal-page/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-withdrawal-page/1."
goal: "Parse the biomcp.drug-withdrawal-page/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-withdrawal-page/1
kind: reference
verified: 2026-12-11
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-withdrawal-page/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-withdrawal-page/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugWithdrawalPage](#reply_drugwithdrawalpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugWithdrawalPage

Matching indications from the FDA withdrawal list.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DrugWithdrawal](#reply_drugwithdrawal) | Rows as listed by FDA. Optional. |
| `seed_date` | string or null | Collection date when the shipped table answered. Optional. |
| `total` | integer (uint64) | Number of matching indications. |

### Other types in this reply

One more type appear only in this reply: [Reply_DrugWithdrawal](#reply_drugwithdrawal). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_DrugWithdrawal

One indication FDA lists as withdrawn from accelerated approval for cancer, as FDA printed it.

| Field | Type | Meaning |
| --- | --- | --- |
| `approval_date` | string | The accelerated approval date as FDA printed it. |
| `drug` | string | The drug name as FDA printed it. |
| `indication` | string | The indication FDA withdrew. |
| `indication_url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The approval notice linked from the indication, including archived notices. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) | FDA's source table. |
| `withdrawal_date` | string | The withdrawal date as FDA printed it. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
