---
title: Reply of biomcp search grant (biomcp.grant-page/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search grant: the
  fields of schema biomcp.grant-page/2."
goal: "Parse the biomcp.grant-page/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.grant-page/2
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search grant`](/reference/commands/search-grant/) replies with `schema` set to `biomcp.grant-page/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.grant-page/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GrantPage](#reply_grantpage). `query` holds [Reply_GrantSearch](#reply_grantsearch). `query` repeats the request as BioMCP read it.

### Reply_GrantPage

NIH RePORTER award rows in RePORTER's order: one per award and fiscal year, plus one per component of a multi-part award. `page.total` counts these rows, not distinct projects.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | string | How to read the rows: what the total counts, how to add amounts and how names match. |
| `items` | list of [Reply_Grant](#reply_grant) | Award rows on this page. Optional. |

### Reply_GrantSearch

Search research projects in NIH RePORTER by topic, investigator, organization and fiscal year. Each row is one award for one fiscal year: a project funded for five years gives five rows, and a multi-part award gives a parent row plus one row per component (`subproject`). An investigator name matches any investigator with each word anywhere in their name; check `investigators[].profile_id` and search again with investigator_id (--investigator-id on the command line).

| Field | Type | Meaning |
| --- | --- | --- |
| `fiscal_year` | integer (uint32) | One NIH fiscal year, such as 2025; all years by default. Optional. |
| `investigator` | [Reply_Text](/reference/schemas/types/#reply_text) | Principal investigator name, such as "Pasi Janne". Each word matches any part of any investigator's name, so common names find other people; check the profile IDs. Optional. |
| `investigator_id` | integer (uint64) | RePORTER investigator profile ID from `investigators[].profile_id`, such as 1861387. Optional. |
| `limit` | integer (uint32) | Ten award rows by default, one to 100. Optional. |
| `offset` | integer (uint32) | Award rows to skip in RePORTER's order; RePORTER pages at most 15,000 deep. Optional. |
| `organization` | [Reply_Text](/reference/schemas/types/#reply_text) | Funded organization name or part of it, as RePORTER spells it, such as "DANA-FARBER". Optional. |
| `query` | [Reply_Text](/reference/schemas/types/#reply_text) | Words that must all appear in the project title, abstract or terms, such as "KRAS G12C". Optional. |

### Other types in this reply

4 more types appear only in this reply: [Reply_Grant](#reply_grant), [Reply_GrantInstitute](#reply_grantinstitute), [Reply_GrantInvestigator](#reply_grantinvestigator), [Reply_GrantOrganization](#reply_grantorganization). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_Grant

One NIH award, or one component of a multi-part award, for one fiscal year.

| Field | Type | Meaning |
| --- | --- | --- |
| `activity` | [Reply_Text](/reference/schemas/types/#reply_text) or null | NIH activity code, such as R01, R35 or P50. Optional. |
| `award_amount` | integer or null | This fiscal year's total cost in US dollars, direct plus indirect, as RePORTER states it.<br />A parent row's amount already includes its components' amounts. Optional. |
| `core_project` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Core project number shared by every year of the project, such as P50CA265826. Optional. |
| `end` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Project end date, such as 2026-08-31. Optional. |
| `fiscal_year` | integer (uint32) | NIH fiscal year of this award. |
| `institute` | [Reply_GrantInstitute](#reply_grantinstitute) or null | Administering NIH institute or center. Optional. |
| `investigators` | list of [Reply_GrantInvestigator](#reply_grantinvestigator) | Principal investigators as RePORTER names them. Optional. |
| `organization` | [Reply_GrantOrganization](#reply_grantorganization) or null | Funded organization. Optional. |
| `project` | [Reply_Text](/reference/schemas/types/#reply_text) | Full NIH project number for this year, such as 5P50CA265826-04; a parent and its<br />components share it. |
| `start` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Project start date, such as 2021-09-01. Optional. |
| `subproject` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Component ID within a multi-part award; absent on the parent and on single awards. Optional. |
| `title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Title of the funded project. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | RePORTER project details page. Optional. |

### Reply_GrantInstitute

An NIH institute or center.

| Field | Type | Meaning |
| --- | --- | --- |
| `abbreviation` | [Reply_Text](/reference/schemas/types/#reply_text) | Abbreviation, such as NCI. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Full name of the institute or center. Optional. |

### Reply_GrantInvestigator

A principal investigator on an award row.

| Field | Type | Meaning |
| --- | --- | --- |
| `contact` | boolean | Whether this is the contact principal investigator. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Name as RePORTER gives it. |
| `profile_id` | integer or null | RePORTER person profile ID. Optional. |

### Reply_GrantOrganization

A funded organization as RePORTER spells it.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | [Reply_Text](/reference/schemas/types/#reply_text) or null | City where the organization is located. Optional. |
| `country` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Country where the organization is located. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Organization name. Optional. |
| `state` | [Reply_Text](/reference/schemas/types/#reply_text) or null | State or province where the organization is located. Optional. |

</details>

## Next

[`biomcp search grant`](/reference/commands/search-grant/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
