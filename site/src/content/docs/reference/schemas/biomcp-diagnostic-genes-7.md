---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-genes/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-genes/7."
goal: "Parse the biomcp.diagnostic-genes/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-genes/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-genes/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-genes/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticGenes](#reply_diagnosticgenes). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticGenes

[Native](/concepts/glossary/#native) GTR gene relation rows without variant-coverage inference.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete native IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_GtrGeneRow](#reply_gtrgenerow) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Exact owning test accession and version for every row. |

### Other types in this reply

One more type appear only in this reply: [Reply_GtrGeneRow](#reply_gtrgenerow). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_GtrGeneRow

One gene listed for a GTR test version, without the version's identifier.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene` | [Reply_GtrGeneReference](/reference/schemas/types/#reply_gtrgenereference) | Gene identifier and symbol from GTR's `GeneID` and `gene_symbol`, when supplied. |
| `mim_number` | string | Mendelian Inheritance in Man identifier cell, which can be blank. |
| `native_gene_or_snomed_ct_id` | string or null | Unchanged nonempty text from GTR's `gene_or_SNOMED_CT_ID` when it does not parse as an NCBI Gene identifier. Optional. |
| `native_medgen` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Separate MedGen identifier from GTR's `GTR_identifier`. Optional. |
| `object_name` | string | Complete object name as text. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Test category reported on the gene row. Optional. |
| `unlisted_test_type` | string or null | Test category outside the listed types, kept as GTR wrote it while test_type stays<br />empty. Optional. |

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
