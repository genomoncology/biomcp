---
title: Reply of biomcp get drug (biomcp.drug-indications/11)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-indications/11."
goal: "Parse the biomcp.drug-indications/11 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-indications/11
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-indications/11`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-indications/11` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugIndications](#reply_drugindications). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugIndications

Source-[native](/concepts/glossary/#native) indication wording, populations and combinations.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Source-native drug identity shared by all indication records. |
| `indication_attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) or null | Attribution shared by Open Targets indications. ChEMBL identifies each claim separately. Optional. |
| `indications` | [Reply_Section_DrugRecords_DrugIndicationRow](/reference/schemas/types/#reply_section_drugrecords_drugindicationrow) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `regulatory_context` | string or null | The command for FDA application events matched independently by drug name. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
