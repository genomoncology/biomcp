---
title: Reply of biomcp get pathway (biomcp.pathway-card/12)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pathway: the
  fields of schema biomcp.pathway-card/12."
goal: "Parse the biomcp.pathway-card/12 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pathway-card/12
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pathway`](/reference/commands/get-pathway/) replies with `schema` set to `biomcp.pathway-card/12`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pathway-card/12` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PathwayCard](#reply_pathwaycard). `query` holds [Reply_PathwayGet](#reply_pathwayget). `query` repeats the request as BioMCP read it.

### Reply_PathwayCard

One checked source pathway with supported disclosures and whole [native](/concepts/glossary/#native) text.

| Field | Type | Meaning |
| --- | --- | --- |
| `description_truncated` | boolean or null | Whether the source itself shortened its description, rather than the client. Optional. |
| `events` | [Reply_Section_PathwayEvents](#reply_section_pathwayevents) or null | Requested bounded event page, including unresolved integer references. Optional. |
| `genes` | [Reply_Section_PathwayGenes](#reply_section_pathwaygenes) or null | Requested bounded membership page, including its explicit source state. Optional. |
| `pathway` | [Reply_Pathway](/reference/schemas/types/#reply_pathway) | Source-native identity, species, versions and requested description. |
| `release` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Native Reactome database release, separate from pathway version. Optional. |
| `sections` | list of [Reply_PathwaySection](#reply_pathwaysection) | Source-supported named sections; WikiPathways excludes events. Optional. |

### Reply_PathwayGet

Get a human Reactome R-HSA or WikiPathways WP card, summary, genes, Reactome events or bounded all sections. Reactome genes includes database release and pre-page HGNC counts. Membership implies no therapy, response or actionability. No enrichment is calculated.

| Field | Type | Meaning |
| --- | --- | --- |
| `fresh` | boolean | Request a new source observation. Optional. |
| `gene_products` | boolean | With the genes or all section: keep only gene-product references, as `pathway genes --gene-products` does. Optional. |
| `id` | string | Exact human Reactome or WikiPathways identity without version suffixes. Events need an R-HSA ID. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Retained snapshot, when continuing a source relation. Optional. |
| `section` | [Reply_PathwaySection](#reply_pathwaysection) | Omit for the card; WikiPathways has summary and genes sections. Optional. |
| `section_limit` | integer (uint32) | Bounded initial section size; each all section has its own first page. Optional. |
| `section_offset` | integer (uint32) | Native relation offset for a selected genes or events section. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_PathwaySection](#reply_pathwaysection), [Reply_Section_PathwayEvents](#reply_section_pathwayevents), [Reply_Section_PathwayGenes](#reply_section_pathwaygenes). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_PathwaySection

Supported source-owned pathway disclosures.

| Value | Meaning |
| --- | --- |
| `summary` | Complete native source description. |
| `genes` | Namespaced native participants with exact resolved gene joins. |
| `events` | Native Reactome event objects and unresolved database references. |
| `all` | Each source-supported section's bounded first page. |

### Reply_Section_PathwayEvents

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_PathwayEvents](/reference/schemas/types/#reply_pathwayevents)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_PathwayGenes

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_PathwayGenes](/reference/schemas/types/#reply_pathwaygenes)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

</details>

## Next

[`biomcp get pathway`](/reference/commands/get-pathway/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
