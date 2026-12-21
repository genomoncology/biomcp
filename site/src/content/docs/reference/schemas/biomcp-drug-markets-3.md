---
title: Reply of biomcp get drug (biomcp.drug-markets/3)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-markets/3."
goal: "Parse the biomcp.drug-markets/3 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-markets/3
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-markets/3`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-markets/3` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugMarkets](/reference/schemas/types/#reply_drugmarkets), a shared type. `query` holds [Reply_DrugMarketsGet](#reply_drugmarketsget). `query` repeats the request as BioMCP read it.

### Reply_DrugMarketsGet

A drug name's registration row in each market BioMCP reads: US FDA (Drugs@FDA), the EU centralised procedure (EMA) and WHO prequalification.

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete brand or generic name, looked up in each market's source on its own. |
| `section` | list of [Reply_DrugSection](/reference/schemas/types/#reply_drugsection) | The markets section, alone. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) or null | One market's source, to read only that market: drugsfda, ema or who-pq. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
