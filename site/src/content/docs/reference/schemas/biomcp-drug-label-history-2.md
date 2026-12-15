---
title: Reply of biomcp get drug (biomcp.drug-label-history/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-label-history/2."
goal: "Parse the biomcp.drug-label-history/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-label-history/2
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-label-history/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-label-history/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugLabelHistory](#reply_druglabelhistory). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugLabelHistory

The version of one section of an application's label in which searched text first appears.

| Field | Type | Meaning |
| --- | --- | --- |
| `answer` | [Reply_Text](/reference/schemas/types/#reply_text) | What the versions read establish about when the text appeared. |
| `before` | [Reply_LabelVersion](/reference/schemas/types/#reply_labelversion) or null | The latest version before `first` whose section was read and holds no searched text. Optional. |
| `first` | [Reply_LabelVersionMatch](/reference/schemas/types/#reply_labelversionmatch) or null | The earliest confirmed match read, if the reply can establish one. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | The Drugs@FDA application. |
| `method` | [Reply_Text](/reference/schemas/types/#reply_text) | How versions were chosen, and the assumption the answer rests on when it rests on one. |
| `not_opened` | integer (uint32) | Versions this call never opened. An unopened version leaves the answer open if it<br />precedes the earliest match or if no match was found. Optional. |
| `on_or_before` | boolean | True when any version older than `first` was unreadable or unopened.<br />The first appearance could be earlier than `first`. Optional. |
| `read` | list of [Reply_LabelVersion](/reference/schemas/types/#reply_labelversion) | Every version opened, oldest first, with what reading it found. |
| `section` | [Reply_LabelHistorySection](/reference/schemas/types/#reply_labelhistorysection) | The section searched. |
| `stopped` | boolean | True when the call stopped at its read bound or time limit before the search finished;<br />the reply's next step continues with `--every-version` and `--section-offset`. Optional. |
| `versions` | integer (uint32) | Label versions Drugs@FDA lists for the application: one per distinct label PDF. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
