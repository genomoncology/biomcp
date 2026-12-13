---
title: Reply of biomcp get cell-line (biomcp.cell-line-card/11)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get cell-line: the
  fields of schema biomcp.cell-line-card/11."
goal: "Parse the biomcp.cell-line-card/11 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.cell-line-card/11
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get cell-line`](/reference/commands/get-cell-line/) replies with `schema` set to `biomcp.cell-line-card/11`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.cell-line-card/11` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_CellLineCard](#reply_celllinecard). `query` holds [Reply_CellLineGet](/reference/schemas/types/#reply_celllineget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_CellLineCard

One requested cell identity with explicit ambiguity and requested section states.

| Field | Type | Meaning |
| --- | --- | --- |
| `candidates` | list of [Reply_CellLineHeader](/reference/schemas/types/#reply_celllineheader) | Candidate identities without first-hit selection. Optional. |
| `dates` | [Reply_CellLineEntryDates](#reply_celllineentrydates) or null | Selected entry dates and version, separate from release metadata. Optional. |
| `fetched` | integer or null | Original retrieval seconds, distinct from entry and release dates. Optional. |
| `header` | [Reply_CellLineHeader](/reference/schemas/types/#reply_celllineheader) or null | Selected verified identity only. Optional. |
| `input` | [Reply_CellLineInput](/reference/schemas/types/#reply_celllineinput) | Exact original caller identity. |
| `more` | list of [Reply_CellLineSection](/reference/schemas/types/#reply_celllinesection) | Supported disclosures not requested. Optional. |
| `release` | [Reply_SourceRelease](/reference/schemas/types/#reply_sourcerelease) or null | Independently fetched publisher release. Optional. |
| `sections` | [Reply_CellLineSections](#reply_celllinesections) | Only explicitly requested sections carry a state. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | Resolved, absent, ambiguous or failed input outcome. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher URL for the selected identity. Optional. |
| `warnings` | [Reply_Capped_CellLineWarning](#reply_capped_celllinewarning) or null | Selected card warnings, up to three whole rows; not a fetch state. Optional. |

### Other types in this reply

8 more types appear only in this reply: [Reply_Capped_CellLineWarning](#reply_capped_celllinewarning), [Reply_CellLineEntryDates](#reply_celllineentrydates), [Reply_CellLineSections](#reply_celllinesections), [Reply_Section_CellLineChembl](#reply_section_celllinechembl), [Reply_Section_CellLineIdentityPage](#reply_section_celllineidentitypage), [Reply_Section_CellLineNames](#reply_section_celllinenames), [Reply_Section_CellLineVariants](#reply_section_celllinevariants), [Reply_Section_CellLineXrefs](#reply_section_celllinexrefs). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_Capped_CellLineWarning

A list cut to a maximum length. `total` counts the items before the cut.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_CellLineWarning](/reference/schemas/types/#reply_celllinewarning) | The items, in the source's order. Optional. |
| `total` | integer (uint64) | How many distinct items there were before the cut. |

### Reply_CellLineEntryDates

Entry dates and entry version are independent of dataset release and retrieval time.

| Field | Type | Meaning |
| --- | --- | --- |
| `created` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Source entry creation date. Optional. |
| `updated` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Source entry update date. Optional. |
| `version` | integer or null | Source entry version, never a dataset release. Optional. |

### Reply_CellLineSections

Requested sections carry explicit states; absent members were not requested.

| Field | Type | Meaning |
| --- | --- | --- |
| `chembl` | [Reply_Section_CellLineChembl](#reply_section_celllinechembl) or null | Requested chembl section state. Optional. |
| `identity` | [Reply_Section_CellLineIdentityPage](#reply_section_celllineidentitypage) or null | Requested identity section state. Optional. |
| `names` | [Reply_Section_CellLineNames](#reply_section_celllinenames) or null | Requested names section state. Optional. |
| `variants` | [Reply_Section_CellLineVariants](#reply_section_celllinevariants) or null | Requested variants section state. Optional. |
| `xrefs` | [Reply_Section_CellLineXrefs](#reply_section_celllinexrefs) or null | Requested xrefs section state. Optional. |

### Reply_Section_CellLineChembl

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CellLineChembl](/reference/schemas/types/#reply_celllinechembl)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_CellLineIdentityPage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CellLineIdentityPage](/reference/schemas/types/#reply_celllineidentitypage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_CellLineNames

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CellLineNames](/reference/schemas/types/#reply_celllinenames)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_CellLineVariants

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CellLineVariants](/reference/schemas/types/#reply_celllinevariants)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_CellLineXrefs

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CellLineXrefs](/reference/schemas/types/#reply_celllinexrefs)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

</details>

## Next

[`biomcp get cell-line`](/reference/commands/get-cell-line/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
