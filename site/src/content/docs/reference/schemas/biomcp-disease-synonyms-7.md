---
title: Reply of biomcp get disease (biomcp.disease-synonyms/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-synonyms/7."
goal: "Parse the biomcp.disease-synonyms/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-synonyms/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-synonyms/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-synonyms/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseaseSynonyms](#reply_diseasesynonyms). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseaseSynonyms

One publisher synonym page with scope and language.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component use terms, independent of row provenance. Optional. |
| `items` | list of [Reply_DiseaseSynonymItem](#reply_diseasesynonymitem) | Rows as the source gives them. Totals in `page` count rows, not distinct records. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DiseaseSynonym](#reply_diseasesynonym), [Reply_DiseaseSynonymItem](#reply_diseasesynonymitem). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DiseaseSynonym

A publisher synonym with its scope and language.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher record and version. |
| `language` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source language tag. Optional. |
| `scope` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Publisher scope predicate. Optional. |
| `value` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete synonym text. |

### Reply_DiseaseSynonymItem

One synonym text, stated by its first source row and by any other rows listed with it.

| Field | Type | Meaning |
| --- | --- | --- |
| `also_stated_by` | list of [Reply_DiseaseSynonym](#reply_diseasesynonym) | Other source rows stating the same text, ignoring letter case, each with its own spelling, scope and record. Optional. |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Publisher record and version. |
| `language` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source language tag. Optional. |
| `scope` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Publisher scope predicate. Optional. |
| `value` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete synonym text. |

</details>

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
