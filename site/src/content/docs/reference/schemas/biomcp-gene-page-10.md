---
title: Reply of biomcp search gene (biomcp.gene-page/10)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search gene: the
  fields of schema biomcp.gene-page/10."
goal: "Parse the biomcp.gene-page/10 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gene-page/10
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search gene`](/reference/commands/search-gene/) replies with `schema` set to `biomcp.gene-page/10`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gene-page/10` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GenePage](#reply_genepage). `query` holds [Reply_GeneSearch](#reply_genesearch). `query` repeats the request as BioMCP read it.

### Reply_GenePage

One page of gene headers.

| Field | Type | Meaning |
| --- | --- | --- |
| `clingen_regions_matched` | integer or null | How many ClinGen dosage regions matched, placed before the gene rows; the regions follow them in `regions`, and regions_only returns the regions alone. Optional. |
| `items` | list of [Reply_GeneHeader](/reference/schemas/types/#reply_geneheader) | Headers after ranking and paging. Optional. |
| `regions` | list of [Reply_ClinGenRegion](#reply_clingenregion) | ClinGen region dosage curations (ISCA regions) for --band, --region or an ISCA ID query, in source order and outside gene paging; at most 50. Optional. |
| `regions_total` | integer or null | Matching ClinGen regions, present only when more matched than `regions` holds; narrow the band or interval for the rest. Optional. |

### Reply_GeneSearch

Search genes by text, cytoband, or their intersection, with ClinGen dosage regions that match.

| Field | Type | Meaning |
| --- | --- | --- |
| `band` | [Reply_Cytoband](#reply_cytoband) | A cytoband prefix. Also lists ClinGen dosage regions whose band span contains it, such as 15q12 in 15q11.2-q13.1. Optional. |
| `limit` | integer (uint32) | Number of results per page. Optional. |
| `locus_group` | [Reply_LocusGroup](/reference/schemas/types/#reply_locusgroup) | Optional HGNC locus group intersected with the selector. Optional. |
| `offset` | integer (uint32) | Number of results to skip. Optional. |
| `query` | [Reply_Text](/reference/schemas/types/#reply_text) | Words matched against symbols, previous symbols, aliases and names; a ClinGen ISCA ID, such as ISCA-37400, returns that region. Optional. |
| `region` | [Reply_VariantRegion](/reference/schemas/types/#reply_variantregion) | A GRCh38 interval, such as chr16:29600000-30200000. Selects overlapping ClinGen dosage regions; it adds no genes. Optional. |
| `regions_only` | boolean | Return only the ClinGen dosage regions that the band, interval or ISCA ID matches, without gene rows. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_ClinGenRegion](#reply_clingenregion), [Reply_ClinGenRegionDosage](#reply_clingenregiondosage), [Reply_Cytoband](#reply_cytoband). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_ClinGenRegion

One ClinGen region dosage curation (an ISCA region) from the GRCh38 region file.

| Field | Type | Meaning |
| --- | --- | --- |
| `cytoband` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Chromosome band ClinGen gives for the region, such as 16p11.2. Optional. |
| `date` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Date ClinGen last evaluated the region, spelled as ClinGen spells it. Optional. |
| `haploinsufficiency` | [Reply_ClinGenRegionDosage](#reply_clingenregiondosage) or null | Haploinsufficiency (copy loss) assessment. Optional. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) | ClinGen ISCA region identifier, such as ISCA-37400. |
| `location` | [Reply_Text](/reference/schemas/types/#reply_text) or null | GRCh38 location as published, such as chr16:29638676-30188531. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Region name in ClinGen's words. Optional. |
| `triplosensitivity` | [Reply_ClinGenRegionDosage](#reply_clingenregiondosage) or null | Triplosensitivity (copy gain) assessment. Optional. |

### Reply_ClinGenRegionDosage

One ClinGen region dosage assessment.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ClinGen's wording of what the score means. Optional. |
| `disease_id` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Disease the assessment names, usually a MONDO identifier. Optional. |
| `pmids` | list of [Reply_Pmid](/reference/schemas/types/#reply_pmid) | PubMed identifiers of the supporting papers, in ClinGen's order. Optional. |
| `score` | integer (uint32) | ClinGen score: 0 no evidence, 1 little, 2 some, 3 sufficient evidence for dosage pathogenicity, 30 autosomal recessive, 40 dosage sensitivity unlikely. |

### Reply_Cytoband

A single nuclear cytogenetic band, without a range or location descriptor.

Type: string.

</details>

## Next

[`biomcp search gene`](/reference/commands/search-gene/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
