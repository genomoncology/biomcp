---
title: Reply of biomcp get disease (biomcp.disease-xrefs/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-xrefs/7."
goal: "Parse the biomcp.disease-xrefs/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-xrefs/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-xrefs/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-xrefs/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseaseXrefs](#reply_diseasexrefs). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseaseXrefs

[Native](/concepts/glossary/#native) cross-reference predicates without equivalence promotion.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component use terms, independent of row provenance. Optional. |
| `items` | list of [Reply_DiseaseXref](#reply_diseasexref) | Rows as the source gives them. Totals in `page` count rows, not distinct records. Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_DiseaseXref](#reply_diseasexref). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_DiseaseXref

One publisher cross-reference and its available outbound target.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher record and version. |
| `description` | string or null | Full description of the cross-reference when supplied. Optional. |
| `object` | [Reply_DiseaseEndpoint](/reference/schemas/types/#reply_diseaseendpoint) | Concept at the other end of the relationship. |
| `predicate` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Publisher predicate, without equivalence promotion. |
| `subject` | [Reply_DiseaseEndpoint](/reference/schemas/types/#reply_diseaseendpoint) | Concept at the starting end of the relationship. |
| `target_url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher-supplied HTTP(S) target, copied as supplied. Its destination is unverified. Optional. |

</details>

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
