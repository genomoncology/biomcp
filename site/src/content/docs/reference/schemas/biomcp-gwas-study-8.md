---
title: Reply of biomcp get gwas (biomcp.gwas-study/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get gwas: the fields
  of schema biomcp.gwas-study/8."
goal: "Parse the biomcp.gwas-study/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gwas-study/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get gwas`](/reference/commands/get-gwas/) replies with `schema` set to `biomcp.gwas-study/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gwas-study/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GwasStudy](#reply_gwasstudy). `query` holds [Reply_GwasGet](/reference/schemas/types/#reply_gwasget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_GwasStudy

Exact study card: the Catalog's study record under its own reply schema.

| Field | Type | Meaning |
| --- | --- | --- |
| `array_manufacturers` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Makers of the genotyping arrays the study used. Optional. |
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

## Next

[`biomcp get gwas`](/reference/commands/get-gwas/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
