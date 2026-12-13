---
title: Reply of biomcp get drug (biomcp.drug-regulatory/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-regulatory/9."
goal: "Parse the biomcp.drug-regulatory/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-regulatory/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-regulatory/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-regulatory/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugRegulatory](#reply_drugregulatory). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugRegulatory

Source-scoped regulator events preserving date roles and original status.

| Field | Type | Meaning |
| --- | --- | --- |
| `date_roles` | list of [Reply_AuthorizationDateRole](/reference/schemas/types/#reply_authorizationdaterole) | The publisher's description of each date role. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Selected [native](/concepts/glossary/#native) identity, checked independently of section facts. |
| `regulatory` | [Reply_Section_DrugRecords_AuthorizationEvent](/reference/schemas/types/#reply_section_drugrecords_authorizationevent) or null | EMA medicine events. Each indication is the publisher's web summary. Optional. |
| `regulatory_context` | [Reply_Section_DrugRegulatoryContext](/reference/schemas/types/#reply_section_drugregulatorycontext) or null | FDA lookup state and application facts for an Open Targets drug name. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
