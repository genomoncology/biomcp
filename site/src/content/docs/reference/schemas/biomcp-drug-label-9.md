---
title: Reply of biomcp get drug (biomcp.drug-label/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-label/9."
goal: "Parse the biomcp.drug-label/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-label/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-label/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-label/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugLabel](#reply_druglabel). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugLabel

One explicit [native](/concepts/glossary/#native) label heading and text continuation.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | How to read one of those sections, which requested section the label lacks, or why a section returned no text in this reply. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Selected native identity, checked independently of section facts. |
| `label` | [Reply_Section_DrugLabelText](/reference/schemas/types/#reply_section_druglabeltext) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `recent_major_changes` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Lines of the label's Recent Major Changes section, as published, in label order. Optional. |
| `sections` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Section headings from the label, as published, in label order; a search of the label may keep only the sections that matched. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
