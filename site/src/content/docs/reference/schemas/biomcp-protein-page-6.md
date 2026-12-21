---
title: Reply of biomcp search protein (biomcp.protein-page/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search protein: the
  fields of schema biomcp.protein-page/6."
goal: "Parse the biomcp.protein-page/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.protein-page/6
kind: reference
verified: 2026-12-09
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search protein`](/reference/commands/search-protein/) replies with `schema` set to `biomcp.protein-page/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.protein-page/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ProteinPage](#reply_proteinpage). `query` holds [Reply_ProteinSearch](#reply_proteinsearch). `query` repeats the request as BioMCP read it.

### Reply_ProteinPage

Source-ordered human reviewed protein headers.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ProteinHeader](/reference/schemas/types/#reply_proteinheader) | Whole [native](/concepts/glossary/#native) rows in source order; totals apply only to this collection. Optional. |

### Reply_ProteinSearch

Search five reviewed human UniProt headers by literal text or exact gene. No variant effect, structure, interaction or clinical meaning is inferred. No bioinformatics tool runs.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) | Gene symbol, alias or previous symbol; looked up in HGNC first and searched under the approved symbol. Optional. |
| `limit` | integer (uint32) | Five rows by default; no more than 25. Optional. |
| `offset` | integer (uint32) | Source/retained result offset. Optional. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact retained collection identity. Optional. |
| `query` | [Reply_Text](/reference/schemas/types/#reply_text) | Literal text, exclusive with gene. Optional. |
| `reviewed` | boolean | Reviewed human scope stays enabled; unreviewed search is deferred. Optional. |

## Next

[`biomcp search protein`](/reference/commands/search-protein/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
