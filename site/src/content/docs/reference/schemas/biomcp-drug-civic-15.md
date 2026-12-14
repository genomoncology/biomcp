---
title: Reply of biomcp get drug (biomcp.drug-civic/15)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-civic/15."
goal: "Parse the biomcp.drug-civic/15 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-civic/15
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-civic/15`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-civic/15` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugCivic](#reply_drugcivic). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugCivic

Complete CIViC therapy/profile context with independent [native](/concepts/glossary/#native) claim continuations.

| Field | Type | Meaning |
| --- | --- | --- |
| `civic` | [Reply_Section_DrugCivicStreams](/reference/schemas/types/#reply_section_drugcivicstreams) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Selected native identity, checked independently of section facts. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
