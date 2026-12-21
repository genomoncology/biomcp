---
title: Reply of biomcp search drug (biomcp.drug-purple-book-page/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-purple-book-page/2."
goal: "Parse the biomcp.drug-purple-book-page/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-purple-book-page/2
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-purple-book-page/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-purple-book-page/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugPurpleBookPage](#reply_drugpurplebookpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugPurpleBookPage

Paged presentations from one release, including the date on a zero-match search.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_PurpleBookPresentation](#reply_purplebookpresentation) | FDA rows in BLA and product number order. Optional. |
| `release_month` | [Reply_SourceReleaseDate](/reference/schemas/types/#reply_sourcereleasedate) | FDA release month, not the download or import date. |
| `total` | integer (uint64) | Number of matching presentation rows. |

### Other types in this reply

One more type appear only in this reply: [Reply_PurpleBookPresentation](#reply_purplebookpresentation). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PurpleBookPresentation

One product presentation in a dated FDA Purple Book release, with the reference product FDA names for it; a license type outside the listed types is kept as published.

| Field | Type | Meaning |
| --- | --- | --- |
| `applicant` | string or null | Applicant on this FDA presentation row. Optional. |
| `approval_date` | string or null | Approval date cell as FDA prints it. Optional. |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | The application's BLA number. |
| `device` | string or null | Device or presentation wording as FDA lists it. Optional. |
| `first_interchangeable_exclusivity_expiration` | string or null | First interchangeable exclusivity expiration date cell as FDA prints it. Optional. |
| `interchangeability_date` | string or null | Interchangeability approval date cell as FDA prints it. Optional. |
| `interchangeable` | boolean | Whether FDA lists the presentation as interchangeable. |
| `license_type` | [Reply_PurpleBookLicense](/reference/schemas/types/#reply_purplebooklicense) or null | FDA's published license type for this presentation, when it is one of the listed types. Optional. |
| `name` | string | The FDA proprietary name. |
| `product_number` | string | FDA product number, distinguishing presentations within a BLA. |
| `proper_name` | string | The FDA proper name. |
| `reference_bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) or null | BLA of the one standalone application whose names match the reference names FDA lists. Optional. |
| `reference_bla_candidates` | list of [Reply_DrugId](/reference/schemas/types/#reply_drugid) | Candidate BLAs when FDA's reference names occur under several applications. Optional. |
| `reference_name` | string | The FDA reference product's proprietary name, empty when none is listed. |
| `reference_proper_name` | string | The FDA reference product's proper name, empty when none is listed. |
| `route` | string or null | Route of administration as FDA lists it. Optional. |
| `strength` | string or null | Strength as FDA lists it. Optional. |
| `unlisted_license_type` | string or null | A license type FDA prints that is not one of the listed types, kept as published while license_type stays empty. Optional. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
