---
title: Reply of biomcp search gwas (biomcp.gwas-study-page/3)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search gwas: the
  fields of schema biomcp.gwas-study-page/3."
goal: "Parse the biomcp.gwas-study-page/3 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gwas-study-page/3
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search gwas`](/reference/commands/search-gwas/) replies with `schema` set to `biomcp.gwas-study-page/3`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gwas-study-page/3` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GwasStudyPage](#reply_gwasstudypage). `query` holds [Reply_GwasSearch](/reference/schemas/types/#reply_gwassearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_GwasStudyPage

Catalog study records for a publication or an exact unpublished accession.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_GwasSearch](/reference/schemas/types/#reply_gwassearch) or null | Same publication and study result mode. Optional. |
| `items` | list of [Reply_GwasStudyRow](#reply_gwasstudyrow) | Source study records and their [native](/concepts/glossary/#native) association totals. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | Native study page scope and total. |

### Other types in this reply

One more type appear only in this reply: [Reply_GwasStudyRow](#reply_gwasstudyrow). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_GwasStudyRow

Source study metadata and the count from its association page.

| Field | Type | Meaning |
| --- | --- | --- |
| `array_manufacturers` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Makers of the genotyping arrays the study used. Optional. |
| `association_count` | integer or null | Catalog association total; absent when the count request fails. Optional. |
| `discovery_ancestries` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Catalog summaries of the discovery sample's ancestry. Optional. |
| `genotyping_technologies` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Genotyping methods the study used, such as `Genome-wide genotyping array`. Optional. |
| `gxe` | boolean or null | Whether the Catalog marks the study as testing gene-environment interaction. Optional. |
| `gxg` | boolean or null | Whether the Catalog marks the study as testing gene-gene interaction. Optional. |
| `id` | [Reply_GwasStudyId](/reference/schemas/types/#reply_gwasstudyid) | Catalog study accession, such as `GCST000035`. |
| `imputed` | boolean or null | Whether the Catalog marks the study's genotypes as imputed. Optional. |
| `initial_sample_description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Whole description of the discovery sample. Optional. |
| `license_url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the terms that apply to the study's data, with no reuse grant inferred. Optional. |
| `ontology_traits` | list of [Reply_GwasTrait](/reference/schemas/types/#reply_gwastrait) | Every ontology term the Catalog mapped the study's traits to. Optional. |
| `platforms` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Description of the genotyping platforms the study used. Optional. |
| `pooled` | boolean or null | Whether the Catalog marks the study's samples as pooled. Optional. |
| `publication` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) or null | PubMed ID of the study's publication. Optional. |
| `replication_ancestries` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Catalog summaries of the replication sample's ancestry. Optional. |
| `replication_sample_description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Whole description of the replication sample. Optional. |
| `reported_traits` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Disease or trait wording the study reported. Optional. |
| `samples` | list of [Reply_GwasStudySample](/reference/schemas/types/#reply_gwasstudysample) | Sample sizes by ancestry that the Catalog lists for an unpublished study. Optional. |
| `snp_count` | integer or null | Number of SNPs the Catalog lists for the study; absent differs from zero. Optional. |
| `summary_statistics_available` | boolean or null | Whether the Catalog lists summary statistics for the study; grants no download or reuse permission. Optional. |
| `summary_statistics_url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the study's summary statistics; not a local download. Optional. |
| `unpublished` | boolean | True when the Catalog lists the study as unpublished. Optional. |
| `user_requested` | boolean or null | Whether the Catalog marks the study as curated at a user's request. Optional. |

</details>

## Next

[`biomcp search gwas`](/reference/commands/search-gwas/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
