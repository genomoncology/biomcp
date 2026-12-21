---
title: Reply of biomcp get gwas (biomcp.gwas-ancestries/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get gwas: the fields
  of schema biomcp.gwas-ancestries/7."
goal: "Parse the biomcp.gwas-ancestries/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gwas-ancestries/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get gwas`](/reference/commands/get-gwas/) replies with `schema` set to `biomcp.gwas-ancestries/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gwas-ancestries/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GwasAncestries](#reply_gwasancestries). `query` holds [Reply_GwasGet](/reference/schemas/types/#reply_gwasget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_GwasAncestries

Bounded retained ancestry relation for one exact study.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_GwasGet](/reference/schemas/types/#reply_gwasget) | Retained relation continuation. Optional. |
| `items` | list of [Reply_GwasAncestry](#reply_gwasancestry) | Independent source rows. Optional. |
| `study` | [Reply_GwasStudyId](/reference/schemas/types/#reply_gwasstudyid) | Exact owning study. |

### Other types in this reply

2 more types appear only in this reply: [Reply_GwasAncestry](#reply_gwasancestry), [Reply_GwasCountry](#reply_gwascountry). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_GwasAncestry

One Catalog ancestry row for a study stage; rows are independent and their counts are never summed.

| Field | Type | Meaning |
| --- | --- | --- |
| `ancestry_groups` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Catalog ancestry categories for the row, such as `European`. Optional. |
| `country_of_origin` | list of [Reply_GwasCountry](#reply_gwascountry) | Countries the sampled individuals come from. Optional. |
| `country_of_recruitment` | list of [Reply_GwasCountry](#reply_gwascountry) | Countries where the individuals were recruited. Optional. |
| `number_of_individuals` | integer or null | Number of individuals the row counts; no unique-person total is implied. Optional. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Catalog web address of this ancestry row. |
| `stage` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Study stage the row describes, discovery or replication, in the Catalog's wording. Optional. |

### Reply_GwasCountry

Country, area and region wording the Catalog gives for a sample's origin or recruitment.

| Field | Type | Meaning |
| --- | --- | --- |
| `country` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Country wording, including `NR` for not reported. Optional. |
| `major_area` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Major geographic area the Catalog assigns to the country. Optional. |
| `region` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Geographic region the Catalog assigns to the country. Optional. |

</details>

## Next

[`biomcp get gwas`](/reference/commands/get-gwas/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
