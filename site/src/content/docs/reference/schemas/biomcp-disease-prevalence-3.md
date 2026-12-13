---
title: Reply of biomcp get disease (biomcp.disease-prevalence/3)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get disease: the
  fields of schema biomcp.disease-prevalence/3."
goal: "Parse the biomcp.disease-prevalence/3 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-prevalence/3
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get disease`](/reference/commands/get-disease/) replies with `schema` set to `biomcp.disease-prevalence/3`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-prevalence/3` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiseasePrevalence](#reply_diseaseprevalence). `query` holds [Reply_DiseaseGet](/reference/schemas/types/#reply_diseaseget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiseasePrevalence

Orphanet epidemiology for each linked Orphanet disorder, without pooling or ranking estimates.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component use terms, independent of row provenance. Optional. |
| `items` | list of [Reply_OrphanetEpidemiologyItem](#reply_orphanetepidemiologyitem) | Rows as the source gives them. Totals in `page` count rows, not distinct records. Optional. |
| `links` | list of [Reply_DiseaseRelation](/reference/schemas/types/#reply_diseaserelation) | Orphanet links of a MONDO or DOID concept; empty when an Orphanet code was requested. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_OrphadataExportAttributions](#reply_orphadataexportattributions), [Reply_OrphanetEpidemiologyItem](#reply_orphanetepidemiologyitem), [Reply_OrphanetPrevalence](#reply_orphanetprevalence). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_OrphadataExportAttributions

Publisher attribution for each contributing Orphadata export.

| Field | Type | Meaning |
| --- | --- | --- |
| `onset_and_inheritance` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) or null | Provenance of ages of onset and types of inheritance. Optional. |
| `prevalence` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) or null | Provenance of the prevalence and incidence estimates. Optional. |

### Reply_OrphanetEpidemiologyItem

One Orphanet disorder's epidemiology from the synchronized Orphadata files, with the provenance of each export and the statement Orphanet asks results to carry.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Orphadata record. When exports share a known version, the primary export's date is retained. |
| `disorder_type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher disorder type, such as disease or malformation syndrome. Optional. |
| `export_attributions` | [Reply_OrphadataExportAttributions](#reply_orphadataexportattributions) or null | The version and release date of each export that contributed to this item. Optional. |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Orphanet disorder as `Orphanet:&lt;ORPHAcode&gt;`. |
| `inheritance` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Types of inheritance in file order. Optional. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher disorder name. Optional. |
| `notice` | string | Statement Orphanet's legal notice asks every result from its data to carry. |
| `onset` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Average ages of onset in file order. Optional. |
| `prevalence` | list of [Reply_OrphanetPrevalence](#reply_orphanetprevalence) | Prevalence and incidence estimates in file order. Optional. |

### Reply_OrphanetPrevalence

One Orphanet epidemiology estimate exactly as Orphadata publishes it.

| Field | Type | Meaning |
| --- | --- | --- |
| `class` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher prevalence class, such as `1-9 / 100 000`. Optional. |
| `geography` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Geographic area of the estimate. Optional. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher estimate identifier. Optional. |
| `kind` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Estimate type, such as point prevalence, prevalence at birth, annual incidence or cases/families. Optional. |
| `pmids` | list of [Reply_Text](/reference/schemas/types/#reply_text) | PubMed identifiers written in the source text. Optional. |
| `qualification` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Whether the publisher gives a value and class, a class only, or counted cases or families. Optional. |
| `source` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher source text, such as `15108197[PMID]` or `[EXPERT]`. Optional. |
| `validation` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher validation status. Optional. |
| `value` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher mean value as written: per 100,000 people for a value-and-class estimate, a count for<br />cases or families. Omitted for a class-only estimate, where the file writes 0.0. Optional. |

</details>

## Next

[`biomcp get disease`](/reference/commands/get-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
