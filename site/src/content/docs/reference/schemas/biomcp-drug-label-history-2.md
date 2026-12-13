---
title: Reply of biomcp get drug (biomcp.drug-label-history/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-label-history/2."
goal: "Parse the biomcp.drug-label-history/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-label-history/2
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-label-history/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-label-history/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugLabelHistory](#reply_druglabelhistory). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugLabelHistory

The version of one section of an application's label in which searched text first appears.

| Field | Type | Meaning |
| --- | --- | --- |
| `answer` | [Reply_Text](/reference/schemas/types/#reply_text) | What the versions read establish about when the text appeared. |
| `before` | [Reply_LabelVersion](#reply_labelversion) or null | The latest version before `first` whose section was read and holds no searched text. Optional. |
| `first` | [Reply_LabelVersionMatch](#reply_labelversionmatch) or null | The earliest confirmed match read, if the reply can establish one. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | The Drugs@FDA application. |
| `method` | [Reply_Text](/reference/schemas/types/#reply_text) | How versions were chosen, and the assumption the answer rests on when it rests on one. |
| `not_opened` | integer (uint32) | Versions this call never opened. An unopened version leaves the answer open if it<br />precedes the earliest match or if no match was found. Optional. |
| `on_or_before` | boolean | True when any version older than `first` was unreadable or unopened.<br />The first appearance could be earlier than `first`. Optional. |
| `read` | list of [Reply_LabelVersion](#reply_labelversion) | Every version opened, oldest first, with what reading it found. |
| `section` | [Reply_LabelHistorySection](#reply_labelhistorysection) | The section searched. |
| `stopped` | boolean | True when the call stopped at its read bound or time limit before the search finished;<br />the reply's next step continues with `--every-version` and `--section-offset`. Optional. |
| `versions` | integer (uint32) | Label versions Drugs@FDA lists for the application: one per distinct label PDF. |

### Other types in this reply

4 more types appear only in this reply: [Reply_LabelHistorySection](#reply_labelhistorysection), [Reply_LabelVersion](#reply_labelversion), [Reply_LabelVersionMatch](#reply_labelversionmatch), [Reply_LabelVersionState](#reply_labelversionstate). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_LabelHistorySection

A prescribing-information section, named as openFDA names its label fields.

Type: string.

### Reply_LabelVersion

One label version: the supplement whose approval it came with, and what reading it found.

| Field | Type | Meaning |
| --- | --- | --- |
| `approved` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Status date the regulator gives the supplement's approval. Optional. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the label document archived for the supplement. Optional. |
| `letter` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the approval letter archived for the supplement. Optional. |
| `state` | [Reply_LabelVersionState](#reply_labelversionstate) | What reading this version found. |
| `submission` | [Reply_Text](/reference/schemas/types/#reply_text) | Submission type and number, such as `SUPPL 4`. |

### Reply_LabelVersionMatch

The first matching version and the sentences that hold the searched text.

| Field | Type | Meaning |
| --- | --- | --- |
| `approved` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Status date the regulator gives the supplement's approval. Optional. |
| `heading` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The subsection heading above the passage, as the label's contents name it, such as `6.2 Postmarketing Experience`; absent when the label names none. Optional. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the label document archived for the supplement. Optional. |
| `letter` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address of the approval letter archived for the supplement. Optional. |
| `private_use` | boolean | True when the section's text holds private-use characters, which stand for symbols,<br />digits or letters the PDF's fonts do not name; a searched text with them may be missed. Optional. |
| `sentences` | list of [Reply_Text](/reference/schemas/types/#reply_text) | At most two distinct sentences holding a searched text, each at most 300 characters,<br />as the PDF's text gives them. |
| `state` | [Reply_LabelVersionState](#reply_labelversionstate) | What reading this version found. |
| `submission` | [Reply_Text](/reference/schemas/types/#reply_text) | Submission type and number, such as `SUPPL 4`. |

### Reply_LabelVersionState

What reading one label version found.

Values: `match`, `no-match`, `section-absent`, `not-prescribing-information`, `section-not-bounded`, `older-format`, `no-text`, `too-large`, `garbled`, `partial`, `damaged`, `refused`, `not-fetched`, `private-use`.

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
