---
title: Reply of biomcp get phenotype (biomcp.phenotype-ancestors/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get phenotype: the
  fields of schema biomcp.phenotype-ancestors/2."
goal: "Parse the biomcp.phenotype-ancestors/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.phenotype-ancestors/2
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get phenotype`](/reference/commands/get-phenotype/) replies with `schema` set to `biomcp.phenotype-ancestors/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.phenotype-ancestors/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PhenotypeAncestors](#reply_phenotypeancestors). `query` holds [Reply_PhenotypeGet](/reference/schemas/types/#reply_phenotypeget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PhenotypeAncestors

Every ancestor of one HP term up to the ontology root, as OLS lists them, in one reply.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable publisher component terms. Optional. |
| `fetched` | integer or null | Original source retrieval seconds, distinct from ontology release. Optional. |
| `items` | list of [Reply_PhenotypeAncestor](#reply_phenotypeancestor) | [Native](/concepts/glossary/#native) ordered rows; empty remains an empty collection. Optional. |
| `obsolete` | boolean or null | True when OLS marks the queried term obsolete; an obsolete term lists no ancestors. Optional. |
| `replaced_by` | list of [Reply_PhenotypeAncestor](#reply_phenotypeancestor) | Terms OLS names as replacing an obsolete queried term (IAO:0100001, term replaced by). Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_PhenotypeAncestor](#reply_phenotypeancestor). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PhenotypeAncestor

One HP term with its OLS label; as an ancestor row the queried term is under it, not the path between them.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Ancestor term identifier. |
| `label` | string or null | OLS label of the ancestor. Optional. |

</details>

## Next

[`biomcp get phenotype`](/reference/commands/get-phenotype/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
