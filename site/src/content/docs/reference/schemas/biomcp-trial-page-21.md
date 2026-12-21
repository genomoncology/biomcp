---
title: Reply of biomcp search trial (biomcp.trial-page/21)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search trial: the
  fields of schema biomcp.trial-page/21."
goal: "Parse the biomcp.trial-page/21 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.trial-page/21
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search trial`](/reference/commands/search-trial/) replies with `schema` set to `biomcp.trial-page/21`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.trial-page/21` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_TrialPage](#reply_trialpage). `query` holds [Reply_TrialSearch](/reference/schemas/types/#reply_trialsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_TrialPage

Registry page preserving source order and source processing time.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | string | Publisher attribution. |
| `condition_resolution` | [Reply_TrialConditionResolution](/reference/schemas/types/#reply_trialconditionresolution) or null | Exact condition identity and source-provided mapping, absent for literal text. Optional. |
| `gene_resolution` | [Reply_GeneResolution](/reference/schemas/types/#reply_generesolution) or null | Unresolved gene identity, without a registry request. Optional. |
| `items` | list of [Reply_TrialHeader](#reply_trialheader) | [Native](/concepts/glossary/#native) study headers in registry order. Optional. |
| `site_counts` | [Reply_TrialSiteCounts](#reply_trialsitecounts) or null | With --site-count, in place of rows: facilities in the most matched trials. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | Registry's source processing timestamp, independently of retrieval time. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_TrialHeader](#reply_trialheader), [Reply_TrialSiteCount](#reply_trialsitecount), [Reply_TrialSiteCounts](#reply_trialsitecounts). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_TrialHeader

Small source-attributed trial discovery record.

| Field | Type | Meaning |
| --- | --- | --- |
| `acronym` | string or null | Short name or acronym the registry lists for the study. Optional. |
| `conditions` | [Reply_Capped_Text](/reference/schemas/types/#reply_capped_text) | The first registered condition names, with the registry's total. Optional. |
| `has_results` | boolean or null | Whether the registry says results have been posted, absent when the record carries<br />no flag. Optional. |
| `interventions` | [Reply_Capped_Text](/reference/schemas/types/#reply_capped_text) | The first registered intervention names, with the registry's total. Optional. |
| `matched_arms` | list of [Reply_TrialArm](/reference/schemas/types/#reply_trialarm) | Registry arms linked to the intervention selected with --arms-for. Optional. |
| `nct_id` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | Exact registry identity. |
| `official_title` | string or null | Official protocol title the registry lists. Optional. |
| `phases` | list of string | Exact phase spellings reported by the registry. Optional. |
| `primary_completion` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source primary completion date, when present. Optional. |
| `primary_purpose` | string or null | Registry study purpose, when --arms-for is requested and the source provides it. Optional. |
| `sponsor` | string or null | Lead sponsor as registered. Optional. |
| `start` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source start date, when present. Optional. |
| `status` | string or null | Exact overall status spelling reported by the registry. Optional. |
| `title` | string or null | Source brief title, absent when missing or rejected. Optional. |
| `updated` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Last posted registry update, absent when missing or rejected. Optional. |
| `url` | string or null | Canonical publisher record URL, when available. Optional. |
| `why_stopped` | string or null | The registry's own reason the study stopped early, absent when it gives none. Optional. |

### Reply_TrialSiteCount

One registered facility and the number of trials read that list it.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | string or null | City in which the study site is located. Optional. |
| `country` | string or null | Country in which the study site is located. Optional. |
| `facility` | string | Facility name as registered; a counted site always names one. |
| `trials` | integer (uint64) | Trials read that list this site. |

### Reply_TrialSiteCounts

Facilities counted across the matched trials read, each name exactly as the registry writes it with its city and country; different spellings of one facility stay apart.

| Field | Type | Meaning |
| --- | --- | --- |
| `facilities` | list of [Reply_TrialSiteCount](#reply_trialsitecount) | Facilities by number of trials, most first, then by name. |
| `facilities_total` | integer (uint64) | Distinct facility, city and country rows among the trials read. |
| `trials_matched` | integer (uint64) | Registry total of matched trials. |
| `trials_read` | integer (uint64) | Number of trial records read across the returned registry pages. |

</details>

## Next

[`biomcp search trial`](/reference/commands/search-trial/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
