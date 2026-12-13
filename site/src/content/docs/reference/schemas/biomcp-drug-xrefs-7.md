---
title: Reply of biomcp get drug (biomcp.drug-xrefs/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-xrefs/7."
goal: "Parse the biomcp.drug-xrefs/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-xrefs/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-xrefs/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-xrefs/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugXrefs](#reply_drugxrefs). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugXrefs

A mechanical page of the selected document's complete checked [native](/concepts/glossary/#native) links.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Exact source-selected identity, without choosing any linked product. |
| `xrefs` | [Reply_Section_DrugRecords_DrugIdentityRelation](/reference/schemas/types/#reply_section_drugrecords_drugidentityrelation) | Native links with an exact link count, original version and retrieval date. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
