---
title: Reply of biomcp search drug (biomcp.drug-crl-page/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-crl-page/1."
goal: "Parse the biomcp.drug-crl-page/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-crl-page/1
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-crl-page/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-crl-page/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugCrlPage](#reply_drugcrlpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugCrlPage

A bounded page of published FDA complete response letters, newest letter date first.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Scope note explaining that FDA publishes only some complete response letters. Optional. |
| `items` | list of [Reply_DrugCrlHeader](/reference/schemas/types/#reply_drugcrlheader) | Matching letter headers, newest letter date first. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | [Native](/concepts/glossary/#native) openFDA dataset `last_updated` date, independent of letter dates and retrieval. Optional. |
| `total` | integer (uint64) | Matching published letters. |

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
