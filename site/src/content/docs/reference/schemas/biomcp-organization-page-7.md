---
title: Reply of biomcp search organization (biomcp.organization-page/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search organization:
  the fields of schema biomcp.organization-page/7."
goal: "Parse the biomcp.organization-page/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.organization-page/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search organization`](/reference/commands/search-organization/) replies with `schema` set to `biomcp.organization-page/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.organization-page/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_OrganizationPage](#reply_organizationpage). `query` holds [Reply_OrganizationSearch](#reply_organizationsearch). `query` repeats the request as BioMCP read it.

### Reply_OrganizationPage

Local page of a complete bounded source observation.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_Organization](#reply_organization) | Published organizations in source order, with optional source details. Optional. |

### Reply_OrganizationSearch

Find NCI organizations. Names are not unique; trial counts cover every status, including closed trials. No organization ID or get is available.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | [Reply_Text](/reference/schemas/types/#reply_text) | [Native](/concepts/glossary/#native) organization city. Optional. |
| `country` | [Reply_Text](/reference/schemas/types/#reply_text) | Native organization country. Optional. |
| `distance` | [Reply_Text](/reference/schemas/types/#reply_text) | Positive radius with explicit mi or km units. Optional. |
| `family` | [Reply_Text](/reference/schemas/types/#reply_text) | Native organization family. Optional. |
| `lat` | [Reply_Text](/reference/schemas/types/#reply_text) | Radius center latitude in degrees; requires lon and distance. Optional. |
| `limit` | integer (uint32) | Five headers by default, at most fifty. Optional. |
| `lon` | [Reply_Text](/reference/schemas/types/#reply_text) | Radius center longitude in degrees; requires lat and distance. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | NCI partial organization name; names are not unique. Optional. |
| `offset` | integer (uint32) | Offset within the complete retained organization snapshot. Optional. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Snapshot identity retained by continuation commands. Optional. |
| `postal_code` | [Reply_Text](/reference/schemas/types/#reply_text) | Native postal code. Optional. |
| `source` | [Reply_OrganizationSource](#reply_organizationsource) | Explicit keyed NCI source. |
| `state` | [Reply_Text](/reference/schemas/types/#reply_text) | Native state or province. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_Organization](#reply_organization), [Reply_OrganizationSource](#reply_organizationsource). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_Organization

One NCI organization search row and the trial search BioMCP offers for its exact name.

| Field | Type | Meaning |
| --- | --- | --- |
| `address_line_1` | [Reply_Text](/reference/schemas/types/#reply_text) or null | First line of the street address. Optional. |
| `address_line_2` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Second line of the street address. Optional. |
| `city` | [Reply_Text](/reference/schemas/types/#reply_text) or null | City in which the organization is located. Optional. |
| `contact_email` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Email address of the public contact. Optional. |
| `contact_name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name of the public contact, such as Site Public Contact. Optional. |
| `contact_phone` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Telephone number of the public contact. Optional. |
| `coordinates` | [Reply_TrialCoordinates](/reference/schemas/types/#reply_trialcoordinates) or null | Geographic point the registry publishes for the organization. Optional. |
| `count` | integer or null | Number of trials the registry lists at this organization, across every trial status,<br />closed trials included. Optional. |
| `country` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Country in which the organization is located. Optional. |
| `email` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Email address published for the organization. Optional. |
| `family` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Organization family or network the registry groups this organization under. Optional. |
| `fax` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Fax number published for the organization. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Organization name as the registry lists it; several locations may share it. Optional. |
| `next` | [Reply_Step](/reference/schemas/types/#reply_step) or null | Search trials at this exact organization name; names may identify several locations. Optional. |
| `postal_code` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Postal or ZIP code of the address. Optional. |
| `state_or_province` | [Reply_Text](/reference/schemas/types/#reply_text) or null | State or province in which the organization is located. Optional. |
| `va` | boolean or null | Whether the registry marks the organization as a Veterans Affairs site. Optional. |

### Reply_OrganizationSource

Organization discovery source.

Values: `nci`.

</details>

## Next

[`biomcp search organization`](/reference/commands/search-organization/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
