---
title: Reply of biomcp search phenotype (biomcp.phenotype-search/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search phenotype:
  the fields of schema biomcp.phenotype-search/7."
goal: "Parse the biomcp.phenotype-search/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.phenotype-search/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search phenotype`](/reference/commands/search-phenotype/) replies with `schema` set to `biomcp.phenotype-search/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.phenotype-search/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PhenotypePage](#reply_phenotypepage). `query` holds [Reply_PhenotypeSearch](/reference/schemas/types/#reply_phenotypesearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PhenotypePage

[Native](/concepts/glossary/#native) HP search header page, without local ranking.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable publisher component terms. Optional. |
| `fetched` | integer or null | Original source retrieval seconds, distinct from ontology release. Optional. |
| `items` | list of [Reply_PhenotypeHeader](#reply_phenotypeheader) | Native ordered rows; empty remains an empty collection. Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_PhenotypeHeader](#reply_phenotypeheader). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PhenotypeHeader

Search result for a possible phenotype term with the provider's match details.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher identity and version when supplied. |
| `id` | [Reply_HpId](/reference/schemas/types/#reply_hpid) | Source HP identity. |
| `label` | string or null | Label of the matching term, including empty text if supplied. Optional. |
| `match_score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Search relevance score as supplied by the provider. Optional. |
| `match_type` | string or null | Provider's category for how the query matched the term. Optional. |
| `matched_field` | string or null | Name of the search field in which the term matched. Optional. |

</details>

## Next

[`biomcp search phenotype`](/reference/commands/search-phenotype/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
