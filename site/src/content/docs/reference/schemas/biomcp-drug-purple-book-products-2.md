---
title: Reply of biomcp search drug (biomcp.drug-purple-book-products/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-purple-book-products/2."
goal: "Parse the biomcp.drug-purple-book-products/2 reply: see what each field
  means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-purple-book-products/2
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-purple-book-products/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-purple-book-products/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugPurpleBookProducts](#reply_drugpurplebookproducts). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugPurpleBookProducts

One complete roster of matching applications from the active FDA release.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_PurpleBookProduct](#reply_purplebookproduct) | Products in BLA order. Optional. |
| `references` | list of [Reply_PurpleBookReference](#reply_purplebookreference) | Reference names and application evidence shared by this roster. Optional. |
| `release_month` | [Reply_SourceReleaseDate](/reference/schemas/types/#reply_sourcereleasedate) | FDA release month. |
| `total` | integer (uint64) | Number of matching applications. |

### Other types in this reply

3 more types appear only in this reply: [Reply_PurpleBookDesignationCount](#reply_purplebookdesignationcount), [Reply_PurpleBookProduct](#reply_purplebookproduct), [Reply_PurpleBookReference](#reply_purplebookreference). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_PurpleBookDesignationCount

How many of an application's matching presentations carry one FDA designation; a designation outside the listed license types is kept as published.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint32) | Presentations carrying this designation. |
| `license_type` | [Reply_PurpleBookLicense](/reference/schemas/types/#reply_purplebooklicense) or null | Published FDA designation, when it is one of the listed license types. Optional. |
| `unlisted_license_type` | string or null | A designation FDA prints that is not one of the listed license types, kept as published while license_type stays empty. Optional. |

### Reply_PurpleBookProduct

One licensed application in a Purple Book release, summarizing its matching presentations' names, designations and dates.

| Field | Type | Meaning |
| --- | --- | --- |
| `applicant` | string or null | FDA applicant, when the release records one. Optional. |
| `approval_date_unreported` | integer or null | Presentations with no approval date, when other presentations have one. Optional. |
| `approval_dates` | list of string | Distinct approval date cells when presentations differ or a cell cannot be ordered. Optional. |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | FDA application number. |
| `designations` | list of [Reply_PurpleBookDesignationCount](#reply_purplebookdesignationcount) | Count of presentations under each FDA designation. |
| `earliest_approval_date` | string or null | Earliest approval date FDA prints among the matching presentations. Optional. |
| `earliest_interchangeability_date` | string or null | Earliest interchangeability approval date FDA prints among the matching presentations. Optional. |
| `first_interchangeable_exclusivity_expiration_unreported` | integer or null | Presentations without an exclusivity expiration date, when other presentations have one. Optional. |
| `first_interchangeable_exclusivity_expirations` | list of string | Distinct first interchangeable exclusivity expiration dates FDA prints. Optional. |
| `interchangeability_date_unreported` | integer or null | Presentations with no interchangeability date, when other presentations have one. Optional. |
| `interchangeability_dates` | list of string | Distinct interchangeability date cells when presentations differ or a cell cannot be ordered. Optional. |
| `name` | string | Proprietary name on the first matching FDA product number. |
| `other_applicants` | list of string | Other applicants FDA lists on matching presentations. Optional. |
| `other_names` | list of string | Other proprietary names FDA lists under this application. Optional. |
| `other_proper_names` | list of string | Other proper names FDA lists under this application. Optional. |
| `presentation_count` | integer (uint32) | Number of matching presentations. |
| `proper_name` | string | Proper name on the first matching FDA product number. |
| `references` | list of [Reply_PurpleBookReference](#reply_purplebookreference) | The reference products for this application when its presentations name several. Optional. |

### Reply_PurpleBookReference

One reference product FDA names for a set of presentations, with the applications its names match.

| Field | Type | Meaning |
| --- | --- | --- |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) or null | BLA when the name pair identifies a single reference application. Optional. |
| `bla_candidates` | list of [Reply_DrugId](/reference/schemas/types/#reply_drugid) | Candidate BLAs when several applications share the published names. Optional. |
| `name` | string | FDA proprietary name of the reference product. |
| `proper_name` | string | FDA proper name of the reference product. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
