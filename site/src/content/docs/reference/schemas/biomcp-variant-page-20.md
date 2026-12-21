---
title: Reply of biomcp search variant (biomcp.variant-page/20)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search variant: the
  fields of schema biomcp.variant-page/20."
goal: "Parse the biomcp.variant-page/20 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.variant-page/20
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search variant`](/reference/commands/search-variant/) replies with `schema` set to `biomcp.variant-page/20`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.variant-page/20` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_VariantPage](#reply_variantpage). `query` holds [Reply_VariantSearch](#reply_variantsearch). `query` repeats the request as BioMCP read it.

### Reply_VariantPage

One [native](/concepts/glossary/#native) variant candidate page; its total and offset are in the shared envelope.

| Field | Type | Meaning |
| --- | --- | --- |
| `build` | [Reply_Build](/reference/schemas/types/#reply_build) or null | Assembly sent to the source, never inferred from a candidate label. Optional. |
| `excluded` | [Reply_VariantSearchExclusions](#reply_variantsearchexclusions) or null | Candidates withheld because they could not be confirmed; the reason says which check. Optional. |
| `filter_terms` | [Reply_ComponentTerms](/reference/schemas/types/#reply_componentterms) or null | Independent publisher terms for named ClinVar filters, present only when requested. Optional. |
| `items` | list of [Reply_VariantHeader](/reference/schemas/types/#reply_variantheader) | Native source order, preserving every candidate including repeated source identities. Optional. |
| `selector_terms` | [Reply_ComponentTerms](/reference/schemas/types/#reply_componentterms) or null | Independent publisher terms for the declared dbNSFP gene/protein selector. Optional. |
| `source_query` | string | Exact query sent to the named source, without rewriting raw query text. |

### Reply_VariantSearch

Discover source candidates by checked selectors or a gene and protein phrase such as BRAF V600E.

| Field | Type | Meaning |
| --- | --- | --- |
| `build` | [Reply_Build](/reference/schemas/types/#reply_build) | MyVariant assembly. Default GRCh38. Required for regions. Optional. |
| `classification` | [Reply_Text](/reference/schemas/types/#reply_text) | ClinVar germline classification property, such as pathogenic or uncertain significance. Requires --source clinvar. Optional. |
| `coding` | [Reply_CodingChange](#reply_codingchange) | Coding HGVS change searched literally in ClinVar with --gene, without choosing a transcript; --source clinvar is optional. Optional. |
| `condition` | [Reply_Text](/reference/schemas/types/#reply_text) | Literal MyVariant clinvar.rcv.conditions.name phrase; source text is not a local diagnosis. Requires a declared protein or region selector. Optional. |
| `gene` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) | Gene symbol for a change selector or a ClinVar gene listing. Optional. |
| `has` | [Reply_VariantSearchField](#reply_variantsearchfield) | Require the selected component's identifier field. Only source-proven mappings are offered. Optional. |
| `limit` | integer (uint32) | Native candidates per page, default 10, maximum 100; all candidates remain candidates. Optional. |
| `offset` | integer (uint32) | Native offset within this command's bounded result window; larger native totals remain visible. Optional. |
| `protein` | [Reply_ProteinQuery](/reference/schemas/types/#reply_proteinquery) | Explicit substitution or synonymous change using checked amino-acid codes. Optional. |
| `query` | [Reply_MyVariantQuery](#reply_myvariantquery) | Gene and protein shorthand such as BRAF V600E. With --source myvariant this is raw MyVariant text, passed and echoed unchanged when component policy allows. Optional. |
| `region` | [Reply_VariantRegion](/reference/schemas/types/#reply_variantregion) | Exact one-based inclusive MyVariant region, such as chr7:55259500-55259600; requires --build. Optional. |
| `review_status` | [Reply_Text](/reference/schemas/types/#reply_text) | Published review status phrase. ClinVar uses its native index; MyVariant requires a protein or region selector. Optional. |
| `source` | [Reply_VariantSearchSource](#reply_variantsearchsource) | Use clinvar with --gene to list VCVs (or with --coding). Use myvariant for raw queries. Optional. |

### Other types in this reply

6 more types appear only in this reply: [Reply_CodingChange](#reply_codingchange), [Reply_MyVariantQuery](#reply_myvariantquery), [Reply_VariantSearchExclusionReason](#reply_variantsearchexclusionreason), [Reply_VariantSearchExclusions](#reply_variantsearchexclusions), [Reply_VariantSearchField](#reply_variantsearchfield), [Reply_VariantSearchSource](#reply_variantsearchsource). Open the list below to read their fields.

<details>
<summary>Fields of the 6 other types</summary>

### Reply_CodingChange

HGVS 21.1 coding edit syntax without a reference. The parser additionally requires increasing range endpoints, different substitution bases and insertion adjacency where literal positions establish it. It does not check transcript sequence or exon boundaries.

Type: string.

### Reply_MyVariantQuery

Explicit MyVariant query text. The schema limits Unicode character count; the parser additionally limits UTF-8 byte count to the same maximum.

Type: string.

### Reply_VariantSearchExclusionReason

Fixed exclusion reasons.

Values: `reference-unconfirmed`, `protein-unconfirmed`.

### Reply_VariantSearchExclusions

Count of candidates withheld from this page, with a stable reason.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint32) | Native candidate count, independent of pagination's consumed positions. |
| `reason` | [Reply_VariantSearchExclusionReason](#reply_variantsearchexclusionreason) | Why these candidates could not be admitted. |

### Reply_VariantSearchField

Source-proven component fields supported by the presence filter.

Values: `clinvar`.

### Reply_VariantSearchSource

The source-native query language exposed by variant search.

Values: `myvariant`, `clinvar`.

</details>

## Next

[`biomcp search variant`](/reference/commands/search-variant/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
