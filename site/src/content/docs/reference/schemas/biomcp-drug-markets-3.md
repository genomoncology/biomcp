---
title: Reply of biomcp get drug (biomcp.drug-markets/3)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-markets/3."
goal: "Parse the biomcp.drug-markets/3 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-markets/3
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-markets/3`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-markets/3` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugMarkets](#reply_drugmarkets). `query` holds [Reply_DrugMarketsGet](#reply_drugmarketsget). `query` repeats the request as BioMCP read it.

### Reply_DrugMarkets

One row per market read, in the order drugsfda, ema, who-pq; `--source` reads one market.

| Field | Type | Meaning |
| --- | --- | --- |
| `markets` | list of [Reply_DrugMarket](#reply_drugmarket) | Each market's row from its own source; a market without a record says so. |

### Reply_DrugMarketsGet

A drug name's registration row in each market BioMCP reads: US FDA (Drugs@FDA), the EU centralised procedure (EMA) and WHO prequalification.

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete brand or generic name, looked up in each market's source on its own. |
| `section` | list of [Reply_DrugSection](/reference/schemas/types/#reply_drugsection) | The markets section, alone. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) or null | One market's source, to read only that market: drugsfda, ema or who-pq. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DrugMarket](#reply_drugmarket), [Reply_DrugMarketState](#reply_drugmarketstate). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DrugMarket

One market's record for the name, as its own source states it.

| Field | Type | Meaning |
| --- | --- | --- |
| `choice` | string or null | How this record was chosen among the matches. Optional. |
| `first_approval` | [Reply_AuthorizationDate](/reference/schemas/types/#reply_authorizationdate) or null | The record's first approval, with the date role the regulator gives it. Optional. |
| `holder` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Sponsor, marketing authorisation holder or applicant the record names. Optional. |
| `matches` | integer or null | How many records in this source matched the name; a found row is one of them. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name the record gives the product, such as a brand, a medicine name or an INN with dosage form and strength. Optional. |
| `reason` | [Reply_Reason](/reference/schemas/types/#reply_reason) or null | Why a failed source gave no answer. Optional. |
| `record` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Regulator's number for the record, such as an FDA application number, an EMA product number or a WHO reference number. Optional. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) | The market's source: drugsfda (US FDA), ema (EU centralised procedure) or who-pq<br />(WHO prequalification). |
| `state` | [Reply_DrugMarketState](#reply_drugmarketstate) | Whether this source has a record for the name. |
| `status` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Each distinct status the regulator states for the record, in its own words. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Public page for the record at the regulator. Optional. |

### Reply_DrugMarketState

Whether a market's source has a record for the name.

Values: `found`, `no-record`, `not-covered`, `failed`.

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
