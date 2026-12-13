---
title: Reply of biomcp get disease (biomcp.disease-phenotypes/11)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-phenotypes/11."
goal: "Parse the biomcp.disease-phenotypes/11 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-phenotypes/11
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-phenotypes/11`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-phenotypes/11` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseasePhenotypes](#reply_diseasephenotypes). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseasePhenotypes

[Native](/concepts/glossary/#native) phenotype association rows without diagnostic inference.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component use terms, independent of row provenance. Optional. |
| `fetched` | integer or null | Original response retrieval Unix seconds, independent of local delivery. Optional. |
| `items` | list of [Reply_DiseaseAssociationItem](/reference/schemas/types/#reply_diseaseassociationitem) | Rows as the source gives them. Totals in `page` count rows, not distinct records. Optional. |

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
