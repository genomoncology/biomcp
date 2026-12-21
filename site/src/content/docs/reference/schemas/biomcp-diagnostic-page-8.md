---
title: Reply of biomcp search diagnostic (biomcp.diagnostic-page/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search diagnostic:
  the fields of schema biomcp.diagnostic-page/8."
goal: "Parse the biomcp.diagnostic-page/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-page/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search diagnostic`](/reference/commands/search-diagnostic/) replies with `schema` set to `biomcp.diagnostic-page/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-page/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticPage](#reply_diagnosticpage). `query` holds [Reply_DiagnosticSearch](/reference/schemas/types/#reply_diagnosticsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticPage

Source-ordered [native](/concepts/glossary/#native) diagnostic and medical-device submission candidates.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete native IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_DiagnosticCandidate](#reply_diagnosticcandidate) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `product_code_counts` | [Reply_DiagnosticProductCodeCounts](#reply_diagnosticproductcodecounts) or null | 510(k) records by product code; present only when `--aggregate product-code` was asked. Optional. |
| `source_query` | string or null | Exact openFDA search expression sent for a PMA, 510(k) or device recall page; it names the field each filter matched. Optional. |

### Other types in this reply

8 more types appear only in this reply: [Reply_DeviceProductCodeCount](#reply_deviceproductcodecount), [Reply_DiagnosticCandidate](#reply_diagnosticcandidate), [Reply_DiagnosticProductCodeCounts](#reply_diagnosticproductcodecounts), [Reply_GtrConditionReference](#reply_gtrconditionreference), [Reply_GtrConditionRelation](#reply_gtrconditionrelation), [Reply_GtrGeneRelation](#reply_gtrgenerelation), [Reply_GtrNameMatch](#reply_gtrnamematch), [Reply_GtrTestRelation](#reply_gtrtestrelation). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_DeviceProductCodeCount

One FDA product code and the matching 510(k) records openFDA's count facet files under it.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint64) | Matching 510(k) records with this product code, from the count reply's `count`. |
| `product_code` | [Reply_Text](/reference/schemas/types/#reply_text) | FDA's three-letter device product code exactly as the count reply's `term` gives it. |

### Reply_DiagnosticCandidate

A conflict is visible once without a selected name or card.

One of these forms:

- `identity_status` is `"pma-submission"`: Native PMA submission; supplements retain their own identity. Fields: `header` ([Reply_DiagnosticPmaHeader](/reference/schemas/types/#reply_diagnosticpmaheader)).
- `identity_status` is `"clearance"`: Native 510(k) record. Fields: `header` (object).
- `identity_status` is `"device-recall"`: One native product recall record; repeated event numbers remain separate records. Fields: `classification` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `header` ([Reply_DeviceRecallHeader](/reference/schemas/types/#reply_devicerecallheader)), `product_description` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `reason` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `identity_status` is `"who-ivd"`: One matched WHO product with cells from its first matching native row. Fields: `id` ([Reply_WhoProductId](/reference/schemas/types/#reply_whoproductid)), `manufacturer` (string), `marker` (string), `prequalification_year` (string), `product_name` (string).
- `identity_status` is `"resolved"`: One resolved native identity. Fields: `header` ([Reply_GtrHeader](/reference/schemas/types/#reply_gtrheader)), `matched` ([Reply_GtrTestRelation](#reply_gtrtestrelation) or null, optional), `name_match` ([Reply_GtrNameMatch](#reply_gtrnamematch) or null, optional).
- `identity_status` is `"missing-card"`: A native relation remains visible without a current card. Fields: `id` ([Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid)), `matched` ([Reply_GtrTestRelation](#reply_gtrtestrelation)).
- `identity_status` is `"conflict"`: Several incompatible native rows with the same exact accession/version. Fields: `id` ([Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid)), `name_match` ([Reply_GtrNameMatch](#reply_gtrnamematch) or null, optional), `problem` ([Reply_Problem](/reference/schemas/types/#reply_problem)).

### Reply_DiagnosticProductCodeCounts

Matching 510(k) records counted by product code with openFDA's count facet (1019).

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DeviceProductCodeCount](#reply_deviceproductcodecount) | Product codes in openFDA's order, most records first. |
| `limit_reached` | boolean | openFDA returned its most codes for one count, 1,000; more codes may exist. A narrower<br />decision-date range lists every code. |
| `sum` | integer (uint64) | Sum of the listed counts and the records without a product code. |
| `sum_matches_total` | boolean | The sum equals the page total, so every matching record is counted under a listed code. |
| `without_product_code` | integer (uint64) | Matching records openFDA counts under an empty product code; omitted when none. Optional. |

### Reply_GtrConditionReference

MedGen identifier and optional display label for a condition named in a test row.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Checked MedGen identifier from the condition row. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Display label for the condition when the row supplies one. Optional. |

### Reply_GtrConditionRelation

One GTR condition row for a test version, with the condition's identifier and label.

| Field | Type | Meaning |
| --- | --- | --- |
| `condition` | [Reply_GtrConditionReference](#reply_gtrconditionreference) | Shared MedGen concept with source label. |
| `mim_number` | string | Mendelian Inheritance in Man identifier cell, which can be blank. |
| `snomed_ct_id` | string | SNOMED CT identifier for the condition, including a blank cell. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Complete owning test accession/version. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Test category reported on the condition relation row. Optional. |
| `unlisted_test_type` | string or null | Test category outside the listed types, kept as GTR wrote it while test_type stays<br />empty. Optional. |

### Reply_GtrGeneRelation

One GTR gene row for a test version. Its numeric gene identifier comes from that row.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene` | [Reply_GtrGeneReference](/reference/schemas/types/#reply_gtrgenereference) | Gene identifier and symbol from NCBI GTR's `GeneID` and `gene_symbol`, when supplied. |
| `mim_number` | string | Mendelian Inheritance in Man identifier cell, which can be blank. |
| `native_gene_or_snomed_ct_id` | string or null | Unchanged nonempty text from NCBI GTR's `gene_or_SNOMED_CT_ID` when it does not parse as an NCBI Gene identifier. Optional. |
| `native_medgen` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Separate MedGen identifier from NCBI GTR's `GTR_identifier`. Optional. |
| `object_name` | string | Complete object name as text. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Complete owning test accession/version. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Test category reported on the gene relation row. Optional. |
| `unlisted_test_type` | string or null | Test category outside the listed types, kept as GTR wrote it while test_type stays<br />empty. Optional. |

### Reply_GtrNameMatch

How `--name` text sits in a GTR test name, ignoring letter case; hyphens and spaces in your text are optional; whole-word rows come first.

Values: `whole-word`, `partial-word`.

### Reply_GtrTestRelation

Test membership for a gene or condition, or an entry from one of the test's method lists.

One of these forms:

- `kind` is `"gene"`: Links one test version to a gene listed for it. Fields: `relation` ([Reply_GtrGeneRelation](#reply_gtrgenerelation)).
- `kind` is `"condition"`: Links one test version to a condition listed for it. Fields: `relation` ([Reply_GtrConditionRelation](#reply_gtrconditionrelation)).
- `kind` is `"method"`: One independent method-list entry. Fields: `relation` ([Reply_GtrMethod](/reference/schemas/types/#reply_gtrmethod)).

</details>

## Next

[`biomcp search diagnostic`](/reference/commands/search-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
