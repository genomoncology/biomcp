---
title: Reply of biomcp get gwas (biomcp.gwas-loci/5)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get gwas: the fields
  of schema biomcp.gwas-loci/5."
goal: "Parse the biomcp.gwas-loci/5 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gwas-loci/5
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get gwas`](/reference/commands/get-gwas/) replies with `schema` set to `biomcp.gwas-loci/5`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gwas-loci/5` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GwasLoci](#reply_gwasloci). `query` holds [Reply_GwasGet](/reference/schemas/types/#reply_gwasget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_GwasLoci

One bounded locus section for an association.

| Field | Type | Meaning |
| --- | --- | --- |
| `association` | [Reply_GwasAssociationId](/reference/schemas/types/#reply_gwasassociationid) | Exact owning association. |
| `continuation` | [Reply_GwasGet](/reference/schemas/types/#reply_gwasget) | Same-resource relation continuation. Optional. |
| `items` | list of [Reply_GwasLocus](#reply_gwaslocus) | [Native](/concepts/glossary/#native) locus rows. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_GwasLocus](#reply_gwaslocus), [Reply_GwasReportedGene](#reply_gwasreportedgene). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_GwasLocus

One association locus with its risk-allele wording and author-reported genes.

| Field | Type | Meaning |
| --- | --- | --- |
| `author_reported_genes` | list of [Reply_GwasReportedGene](#reply_gwasreportedgene) | Genes the study authors reported at this locus. Optional. |
| `description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Catalog's whole description of the locus, such as `Single variant`. Optional. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Catalog web address of this locus record. Optional. |
| `strongest_risk_alleles` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Strongest risk alleles written as rsID and allele, such as `rs7329174-G`. Optional. |

### Reply_GwasReportedGene

Gene the study authors reported at a locus, never inferred from names or position.

| Field | Type | Meaning |
| --- | --- | --- |
| `ensembl_ids` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Ensembl gene accessions the Catalog attaches to the reported gene. Optional. |
| `entrez_ids` | list of [Reply_Text](/reference/schemas/types/#reply_text) | NCBI Entrez gene numbers the Catalog attaches to the reported gene. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Gene symbol the authors reported. Optional. |

</details>

## Next

[`biomcp get gwas`](/reference/commands/get-gwas/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
