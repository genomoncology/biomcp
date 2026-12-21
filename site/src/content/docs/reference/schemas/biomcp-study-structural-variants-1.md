---
title: Reply of biomcp get study (biomcp.study-structural-variants/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get study: the
  fields of schema biomcp.study-structural-variants/1."
goal: "Parse the biomcp.study-structural-variants/1 reply: see what each field
  means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.study-structural-variants/1
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get study`](/reference/commands/get-study/) replies with `schema` set to `biomcp.study-structural-variants/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.study-structural-variants/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_StudyStructuralVariants](#reply_studystructuralvariants). `query` holds [Reply_StudyGet](/reference/schemas/types/#reply_studyget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_StudyStructuralVariants

Gene-filtered structural variant observations from one cBioPortal profile.

| Field | Type | Meaning |
| --- | --- | --- |
| `acquired` | integer or null | Source collection acquisition time. Optional. |
| `entrez_gene_id` | [Reply_NcbiGeneId](/reference/schemas/types/#reply_ncbigeneid) | The gene queried at either site. |
| `items` | list of [Reply_StudyStructuralVariant](#reply_studystructuralvariant) | Source observations in [native](/concepts/glossary/#native) order. |
| `molecular_profile_id` | [Reply_StudyProfileId](/reference/schemas/types/#reply_studyprofileid) | Selected structural variant profile. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | Bounds within the received collection. |
| `study_id` | [Reply_StudyId](/reference/schemas/types/#reply_studyid) | Exact source study ID. |
| `total` | integer (uint64) | Rows in the whole collection, equal to `page.total`. |

### Other types in this reply

One more type appear only in this reply: [Reply_StudyStructuralVariant](#reply_studystructuralvariant). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_StudyStructuralVariant

A fusion or rearrangement observed in one sample.

| Field | Type | Meaning |
| --- | --- | --- |
| `event_info` | [Reply_Text](/reference/schemas/types/#reply_text) or null | cBioPortal's free-text summary of the rearrangement, such as EML4-ALK fusion. Optional. |
| `sample_id` | [Reply_Text](/reference/schemas/types/#reply_text) | cBioPortal sample ID within its study. |
| `site1_hugo_symbol` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Gene symbol cBioPortal gives at the first breakend. Optional. |
| `site2_hugo_symbol` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Gene symbol cBioPortal gives at the second breakend. Optional. |
| `variant_class` | [Reply_Text](/reference/schemas/types/#reply_text) or null | cBioPortal's kind of rearrangement, such as FUSION or DELETION. Optional. |

</details>

## Next

[`biomcp get study`](/reference/commands/get-study/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
