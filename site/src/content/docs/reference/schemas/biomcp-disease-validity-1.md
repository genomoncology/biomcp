---
title: Reply of biomcp get disease (biomcp.disease-validity/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-validity/1."
goal: "Parse the biomcp.disease-validity/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-validity/1
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-validity/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-validity/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseaseValidity](#reply_diseasevalidity). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseaseValidity

A page of separate source assertions with coverage per readable export.

| Field | Type | Meaning |
| --- | --- | --- |
| `coverage` | list of [Reply_DiseaseCurationCoverage](#reply_diseasecurationcoverage) | Coverage and retrieval dates for readable copies. Optional. |
| `items` | list of [Reply_DiseaseCuration](#reply_diseasecuration) | Curations on this page in source order. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DiseaseCuration](#reply_diseasecuration), [Reply_DiseaseCurationCoverage](#reply_diseasecurationcoverage). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DiseaseCuration

One curation keyed by the gene identity in its publisher's export.

One of these forms:

- `source` is `"clingen"`: ClinGen expert panel assessment. Fields: `assertion` ([Reply_ClinGenValidity](/reference/schemas/types/#reply_clingenvalidity)), `gene_id` ([Reply_HgncId](/reference/schemas/types/#reply_hgncid)), `gene_symbol` ([Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) or null, optional).
- `source` is `"gencc"`: One GenCC contributor's submission. Fields: `assertion` ([Reply_GenccSubmission](/reference/schemas/types/#reply_genccsubmission)), `gene_id` ([Reply_HgncId](/reference/schemas/types/#reply_hgncid)), `gene_symbol` ([Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) or null, optional).

### Reply_DiseaseCurationCoverage

Coverage of one local source copy that could be read.

| Field | Type | Meaning |
| --- | --- | --- |
| `export_rows` | integer (uint64) | Rows indexed from the source copy. |
| `matched` | integer (uint64) | Checked disease matches before applying classification and submitter filters. |
| `retrieved` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | UTC retrieval date of the local copy, when known. Optional. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | Export publisher. |

</details>

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
