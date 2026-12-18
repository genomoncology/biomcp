---
title: Reply of biomcp search drug (biomcp.drug-fda-page/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-fda-page/9."
goal: "Parse the biomcp.drug-fda-page/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-fda-page/9
kind: reference
verified: 2026-12-18
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) replies with `schema` set to `biomcp.drug-fda-page/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-fda-page/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugFdaPage](#reply_drugfdapage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugFdaPage

A source-owned application page preserving complete product context and source order.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DrugFdaCandidate](#reply_drugfdacandidate) | [Native](/concepts/glossary/#native) applications and products; a phrase match never establishes equivalence. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | Native dataset last_updated date, independent of event dates and retrieval. Optional. |
| `total` | integer (uint64) | Native application total, independent of product count. |

### Other types in this reply

3 more types appear only in this reply: [Reply_DrugFdaCandidate](#reply_drugfdacandidate), [Reply_DrugFdaLatestSubmission](#reply_drugfdalatestsubmission), [Reply_DrugFdaOriginalApproval](#reply_drugfdaoriginalapproval). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_DrugFdaCandidate

One candidate application and its independent source-listed products.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | Exact application identifier, shared with the retained application identity. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Exact native application identity; no product has been selected. |
| `latest_submission` | [Reply_DrugFdaLatestSubmission](#reply_drugfdalatestsubmission) or null | The submission with the latest status date; omitted when no submission is dated. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact brand wording shared by every product; omitted for zero or differing brands. Optional. |
| `original_approval` | [Reply_DrugFdaOriginalApproval](#reply_drugfdaoriginalapproval) or null | The earliest approved original (ORIG, status AP) submission; omitted when there is none. Optional. |
| `original_submission` | [Reply_DrugFdaSubmission](/reference/schemas/types/#reply_drugfdasubmission) or null | The submission original_approval names, with FDA's review priority and submission class<br />as published; present in a search with an approval window, without its documents. Optional. |
| `products` | list of [Reply_DrugFdaProduct](/reference/schemas/types/#reply_drugfdaproduct) | Every product the application lists, in Drugs@FDA's order. Optional. |

### Reply_DrugFdaLatestSubmission

An application's most recent dated submission as Drugs@FDA states it; often a labeling or efficacy supplement.

| Field | Type | Meaning |
| --- | --- | --- |
| `date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) | Submission status date. |
| `status` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Submission status, such as AP. Optional. |
| `submission_class_code` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Submission class code, such as EFFICACY or LABELING. Optional. |
| `submission_number` | [Reply_Text](/reference/schemas/types/#reply_text) | Submission number, scoped by application and type. |
| `submission_type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Submission type, such as ORIG or SUPPL. Optional. |

### Reply_DrugFdaOriginalApproval

An application's original approval as Drugs@FDA states it.

| Field | Type | Meaning |
| --- | --- | --- |
| `date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) | Submission status date of the original submission. |
| `submission_number` | [Reply_Text](/reference/schemas/types/#reply_text) | Drugs@FDA's sequence number for the original submission within its application. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
