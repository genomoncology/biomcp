---
title: Reply of biomcp pathway genes (biomcp.pathway-genes/11)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp pathway genes: the
  fields of schema biomcp.pathway-genes/11."
goal: "Parse the biomcp.pathway-genes/11 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pathway-genes/11
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp pathway genes`](/reference/commands/pathway-genes/) replies with `schema` set to `biomcp.pathway-genes/11`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pathway-genes/11` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PathwayGenes](/reference/schemas/types/#reply_pathwaygenes), a shared type. `query` holds [Reply_PathwayGenesQuery](#reply_pathwaygenesquery). `query` repeats the request as BioMCP read it.

### Reply_PathwayGenesQuery

Read Reactome references or distinct WikiPathways genes. Both count mapped HGNC genes and unmapped gene products before paging. Reactome gives its release, and details shows physical contexts. No enrichment, therapy, response or actionability.

| Field | Type | Meaning |
| --- | --- | --- |
| `details` | [Reply_Details](#reply_details) | Adds each reference's Reactome `PhysicalEntity` contexts, with their source text whole. Optional. |
| `gene_products` | boolean | Keep only Reactome gene-product references. The left_out field counts the rest by namespace. WikiPathways already returns distinct HGNC genes. Optional. |
| `id` | string | Checked source-owned human pathway identity. |
| `limit` | integer (uint32) | Five complete relation rows by default, at most 200. Optional. |
| `offset` | integer (uint32) | Offset within the retained selected relation. Optional. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Immutable relation snapshot. Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_Details](#reply_details). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_Details

Explicit full physical-context disclosure; omission keeps membership compact.

Values: `details`.

</details>

## Next

[`biomcp pathway genes`](/reference/commands/pathway-genes/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
