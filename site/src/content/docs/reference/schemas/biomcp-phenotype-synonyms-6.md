---
title: Reply of biomcp get phenotype (biomcp.phenotype-synonyms/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get phenotype: the
  fields of schema biomcp.phenotype-synonyms/6."
goal: "Parse the biomcp.phenotype-synonyms/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.phenotype-synonyms/6
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get phenotype`](/reference/commands/get-phenotype/) replies with `schema` set to `biomcp.phenotype-synonyms/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.phenotype-synonyms/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PhenotypeSynonyms](#reply_phenotypesynonyms). `query` holds [Reply_PhenotypeGet](/reference/schemas/types/#reply_phenotypeget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PhenotypeSynonyms

Source synonym rows preserving publisher classes.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable publisher component terms. Optional. |
| `fetched` | integer or null | Original source retrieval seconds, distinct from ontology release. Optional. |
| `items` | list of [Reply_PhenotypeSynonym](#reply_phenotypesynonym) | [Native](/concepts/glossary/#native) ordered rows; empty remains an empty collection. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_PhenotypeSynonym](#reply_phenotypesynonym), [Reply_PhenotypeSynonymClass](#reply_phenotypesynonymclass). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_PhenotypeSynonym

One alternative label for a phenotype term. HPO labels need not have a relationship class.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher provenance. |
| `relationship` | [Reply_PhenotypeSynonymClass](#reply_phenotypesynonymclass) or null | Relationship of the synonym to the primary term as assigned by Monarch. Optional. |
| `value` | string | Whole source text. |

### Reply_PhenotypeSynonymClass

Publisher synonym relationship class.

| Value | Meaning |
| --- | --- |
| `exact` | The synonym denotes the same concept as the primary term. |
| `broad` | The synonym describes a broader concept than the primary term. |
| `narrow` | The synonym describes a narrower concept than the primary term. |
| `related` | The synonym describes a related concept without an exact, broader or narrower classification. |

</details>

## Next

[`biomcp get phenotype`](/reference/commands/get-phenotype/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
