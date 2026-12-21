---
title: Reply of biomcp source (biomcp.switchable-sources/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp source: the fields
  of schema biomcp.switchable-sources/2."
goal: "Parse the biomcp.switchable-sources/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.switchable-sources/2
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp source`](/reference/commands/source/) and [`biomcp source list`](/reference/commands/source-list/) reply with `schema` set to `biomcp.switchable-sources/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.switchable-sources/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_SwitchableSources](#reply_switchablesources). `query` holds [Reply_EmptyQuery](/reference/schemas/types/#reply_emptyquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_SwitchableSources

Source names a hosted request may leave out, and the header that carries them.

| Field | Type | Meaning |
| --- | --- | --- |
| `entries` | list of [Reply_SwitchableSource](#reply_switchablesource) | Accepted source names in public order. Optional. |
| `header` | [Reply_Text](/reference/schemas/types/#reply_text) | Comma-separated hosted HTTP request header. |

### Other types in this reply

One more type appear only in this reply: [Reply_SwitchableSource](#reply_switchablesource). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_SwitchableSource

One source name a hosted request may leave out.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher display name. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | Source name accepted by the hosted header. |
| `usage` | [Reply_Use](/reference/schemas/types/#reply_use) | Publisher use label for the whole source. |

</details>

## Next

[`biomcp source`](/reference/commands/source/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
