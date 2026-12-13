---
title: Reply of biomcp search pgx (biomcp.pgx-discovery/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search pgx: the
  fields of schema biomcp.pgx-discovery/2."
goal: "Parse the biomcp.pgx-discovery/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-discovery/2
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search pgx`](/reference/commands/search-pgx/) replies with `schema` set to `biomcp.pgx-discovery/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-discovery/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxDiscovery](#reply_pgxdiscovery). `query` holds [Reply_PgxSearch](#reply_pgxsearch). `query` repeats the request as BioMCP read it.

### Reply_PgxDiscovery

Drug or variant evidence from the selected source.

One of these forms:

- `representation` is `"pairs"`: CPIC pair rows, with [native](/concepts/glossary/#native) totals. Fields: `header` ([Reply_PgxSearchHeader](#reply_pgxsearchheader)), `items` (list of [Reply_PgxPair](/reference/schemas/types/#reply_pgxpair)), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).
- `representation` is `"clinical"`: ClinPGx clinical annotation rows, with observed totals. Fields: `header` ([Reply_PgxSearchHeader](#reply_pgxsearchheader)), `items` (list of [Reply_PgxAnnotationHeader](/reference/schemas/types/#reply_pgxannotationheader)), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).

### Reply_PgxSearch

CPIC pairs by gene or drug, or ClinPGx clinical annotations by variant or drug. Give one selector and its source. By default, returns five rows per page.

| Field | Type | Meaning |
| --- | --- | --- |
| `cpic_level` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Literal CPIC level, including B/C. Optional. |
| `drug` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Drug name for CPIC or ClinPGx. Optional. |
| `gene` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) | Gene symbol for CPIC pairs. Optional. |
| `limit` | integer (uint32) | Rows per native page. Optional. |
| `offset` | integer (uint32) | Source offset. Optional. |
| `source` | [Reply_PgxSource](/reference/schemas/types/#reply_pgxsource) | Source of pairs or clinical annotations. |
| `variant` | [Reply_RsId](/reference/schemas/types/#reply_rsid) or null | dbSNP rsID for ClinPGx. Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_PgxSearchHeader](#reply_pgxsearchheader). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PgxSearchHeader

Source and selector for a PGx search page.

| Field | Type | Meaning |
| --- | --- | --- |
| `drug` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Selected drug name. Optional. |
| `source` | [Reply_PgxSource](/reference/schemas/types/#reply_pgxsource) | Explicit source. |
| `variant` | [Reply_RsId](/reference/schemas/types/#reply_rsid) or null | Selected dbSNP rsID. Optional. |

</details>

## Next

[`biomcp search pgx`](/reference/commands/search-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
