---
title: Reply of biomcp search disease (biomcp.disease-hpo-page/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search disease: the
  fields of schema biomcp.disease-hpo-page/1."
goal: "Parse the biomcp.disease-hpo-page/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.disease-hpo-page/1
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search disease`](/reference/commands/search-disease/) and [`biomcp get disease`](/reference/commands/get-disease/) reply with `schema` set to `biomcp.disease-hpo-page/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.disease-hpo-page/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_HpoDiseasePage](#reply_hpodiseasepage). `query` holds [Reply_DiseaseSearch](/reference/schemas/types/#reply_diseasesearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_HpoDiseasePage

One page of disease matches from a named HPO release.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_HpoDiseaseMatch](#reply_hpodiseasematch) | Distinct original disease IDs in identifier order. Optional. |
| `release` | string | Publisher release tag shared by all three files. |

### Other types in this reply

3 more types appear only in this reply: [Reply_HpoDiseaseMatch](#reply_hpodiseasematch), [Reply_HpoGeneLink](#reply_hpogenelink), [Reply_HpoTermMatch](#reply_hpotermmatch). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_HpoDiseaseMatch

One disease with positive support in an HPO release for all requested terms.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene_links` | list of [Reply_HpoGeneLink](#reply_hpogenelink) | Gene links supplied for this original ID. Optional. |
| `gene_links_missing` | boolean | The release supplies no gene links for this ID. Optional. |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Disease identifier exactly as supplied, including its namespace. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) | Disease name from the annotation file. |
| `matches` | list of [Reply_HpoTermMatch](#reply_hpotermmatch) | Positive evidence for each requested term. |

### Reply_HpoGeneLink

A gene link an HPO release supplies for the original disease ID.

| Field | Type | Meaning |
| --- | --- | --- |
| `association_type` | [Reply_Text](/reference/schemas/types/#reply_text) | Kind of gene-to-disease link the release states, such as `MENDELIAN`. |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Original NCBI Gene identifier. |
| `source` | [Reply_Text](/reference/schemas/types/#reply_text) | The source named by the release. |
| `symbol` | [Reply_Text](/reference/schemas/types/#reply_text) | Gene symbol from the release. |

### Reply_HpoTermMatch

One requested term and an HPO release's annotations that satisfy it.

| Field | Type | Meaning |
| --- | --- | --- |
| `annotated` | list of [Reply_HpId](/reference/schemas/types/#reply_hpid) | Positive annotation IDs, including exact terms and descendants. |
| `requested` | [Reply_HpId](/reference/schemas/types/#reply_hpid) | Caller-supplied HPO ID. |

</details>

## Next

[`biomcp search disease`](/reference/commands/search-disease/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
