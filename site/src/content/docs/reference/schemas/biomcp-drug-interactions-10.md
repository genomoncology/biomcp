---
title: Reply of biomcp get drug (biomcp.drug-interactions/10)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-interactions/10."
goal: "Parse the biomcp.drug-interactions/10 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-interactions/10
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-interactions/10`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-interactions/10` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugInteractions](#reply_druginteractions). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugInteractions

[Native](/concepts/glossary/#native) DDInter partner rows and levels without invented management text.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What DDInter's files hold: a level per listed pair and no management text; and, for a<br />partner, whether DDInter names that drug at all. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Selected native identity, checked independently of section facts. |
| `interactions` | [Reply_Section_DrugRecords_DrugInteractionClaim](/reference/schemas/types/#reply_section_drugrecords_druginteractionclaim) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `levels` | list of [Reply_DrugLevelCount](/reference/schemas/types/#reply_druglevelcount) | Pairs per DDInter level across every listed pair, not only this page; most severe first. Optional. |
| `partners` | list of [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | DDInter identities the requested partner names; empty when DDInter's files name no such drug. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
