---
title: Reply of biomcp search pgx (biomcp.pgx-page/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search pgx: the
  fields of schema biomcp.pgx-page/8."
goal: "Parse the biomcp.pgx-page/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-page/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search pgx`](/reference/commands/search-pgx/) replies with `schema` set to `biomcp.pgx-page/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-page/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxPage](#reply_pgxpage). `query` holds [Reply_PgxGeneSearch](#reply_pgxgenesearch). `query` repeats the request as BioMCP read it.

### Reply_PgxPage

Independent source-ordered page of complete [native](/concepts/glossary/#native) records.

| Field | Type | Meaning |
| --- | --- | --- |
| `header` | [Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader) | Source and selected context. |
| `items` | list of [Reply_PgxPair](/reference/schemas/types/#reply_pgxpair) | Complete native rows without duplicate summaries. Optional. |
| `page` | [Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo) | Meaning and bounds of this collection. |

### Reply_PgxGeneSearch

Query echoed by the gene-keyed CPIC pair reply.

| Field | Type | Meaning |
| --- | --- | --- |
| `cpic_level` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Optional. |
| `gene` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) |  |
| `limit` | integer (uint32) | Optional. |
| `offset` | integer (uint32) | Optional. |
| `source` | `"cpic"` |  |

## Next

[`biomcp search pgx`](/reference/commands/search-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
