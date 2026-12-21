---
title: Reply of biomcp get disease (biomcp.disease-card/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-card/8."
goal: "Parse the biomcp.disease-card/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-card/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-card/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-card/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseaseCard](#reply_diseasecard). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseaseCard

Exact identity and available pages without hidden enrichment.

| Field | Type | Meaning |
| --- | --- | --- |
| `alias` | [Reply_DiseaseRelation](/reference/schemas/types/#reply_diseaserelation) or null | [Native](/concepts/glossary/#native) relation proving a source-accepted alternate identifier. Optional. |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher record and version. |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `concept` | [Reply_DiseaseConcept](/reference/schemas/types/#reply_diseaseconcept) | The disease identifier and its primary display label. |
| `consider` | list of [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Publisher alternatives, never an automatic replacement. Optional. |
| `definition` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Complete source definition when supplied. Optional. |
| `disorder_type` | [Reply_Text](/reference/schemas/types/#reply_text) | Orphadata disorder type when supplied. Optional. |
| `obsolete` | boolean or null | True when the publisher marks the disease term obsolete, meaning it is retired and should not be used for new records; false when the term is current. Optional. |
| `replaced_by` | list of [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Identifiers that the publisher explicitly recommends in place of this term. Null means no replacement was named. Optional. |
| `requested_id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Exact requested identifier. |
| `returned_id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Actual returned identifier. |
| `sections` | list of [Reply_DiseaseSection](/reference/schemas/types/#reply_diseasesection) | Available named sections. Optional. |

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
