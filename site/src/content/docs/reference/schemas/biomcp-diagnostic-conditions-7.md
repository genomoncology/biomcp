---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-conditions/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-conditions/7."
goal: "Parse the biomcp.diagnostic-conditions/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-conditions/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-conditions/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-conditions/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticConditions](#reply_diagnosticconditions). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticConditions

[Native](/concepts/glossary/#native) GTR condition rows without ontology or clinical conversion.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete native IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_GtrConditionRow](#reply_gtrconditionrow) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Exact owning test accession and version for every row. |

### Other types in this reply

2 more types appear only in this reply: [Reply_GtrConditionMention](#reply_gtrconditionmention), [Reply_GtrConditionRow](#reply_gtrconditionrow). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_GtrConditionMention

A condition named for a GTR test version: its MedGen identifier when the relation report gives one, and its label.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | MedGen identifier from the relation report; absent for a condition named only by the version's list of labels. Optional. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Label for the condition, when the source gives one. Optional. |

### Reply_GtrConditionRow

One condition listed for a GTR test version, without the version's identifier. A condition named only by the version's own list of labels has no MedGen identifier.

| Field | Type | Meaning |
| --- | --- | --- |
| `condition` | [Reply_GtrConditionMention](#reply_gtrconditionmention) | The condition's MedGen identifier, when given, and its label. |
| `mim_number` | string | Mendelian Inheritance in Man identifier cell, which can be blank. |
| `snomed_ct_id` | string | SNOMED CT identifier for the condition, including a blank cell. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Test category reported on the condition row. Optional. |
| `unlisted_test_type` | string or null | Test category outside the listed types, kept as GTR wrote it while test_type stays<br />empty. Optional. |

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
