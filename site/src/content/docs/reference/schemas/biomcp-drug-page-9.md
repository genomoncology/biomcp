---
title: Reply of biomcp search drug (biomcp.drug-page/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-page/9."
goal: "Parse the biomcp.drug-page/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-page/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-page/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-page/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugPage](#reply_drugpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugPage

A single source candidate page in [native](/concepts/glossary/#native) order, without selecting the first hit.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Native candidates, preserving their separate identity levels. Optional. |
| `total` | integer or null | Native total when supplied; absent remains unknown. Optional. |

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
