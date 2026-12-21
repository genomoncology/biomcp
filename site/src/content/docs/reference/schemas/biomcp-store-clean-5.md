---
title: Reply of biomcp store clean (biomcp.store-clean/5)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp store clean: the
  fields of schema biomcp.store-clean/5."
goal: "Parse the biomcp.store-clean/5 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.store-clean/5
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp store clean`](/reference/commands/store-clean/) replies with `schema` set to `biomcp.store-clean/5`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.store-clean/5` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_StoreClean](#reply_storeclean). `query` holds [Reply_EmptyQuery](/reference/schemas/types/#reply_emptyquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_StoreClean

Counts removed by explicit local store cleanup. Fresh state and [bundles](/concepts/glossary/#bundle) remain.

| Field | Type | Meaning |
| --- | --- | --- |
| `files` | integer (uint64) | Older incompatible cache files. |
| `items` | integer (uint64) | Items belonging to removed [pools](/concepts/glossary/#pool). |
| `pools` | integer (uint64) | Expired search pools. |
| `replies` | integer (uint64) | Expired source replies. |
| `skipped_cache` | string or null | Damaged active cache file left for the operator, when only obsolete files could be cleaned. Optional. |
| `snapshots` | integer (uint64) | Expired trial and citation snapshots. |

## Next

[`biomcp store clean`](/reference/commands/store-clean/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
