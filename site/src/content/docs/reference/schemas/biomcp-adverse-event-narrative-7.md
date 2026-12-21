---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-narrative/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-narrative/7."
goal: "Parse the biomcp.adverse-event-narrative/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-narrative/7
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-narrative/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-narrative/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventNarrative](#reply_adverseeventnarrative). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventNarrative

A bounded report section; all rows belong to the exact header and snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact source report identity and version. |
| `narrative` | [Reply_AdverseEventRecords_AdverseEventNarrativeItem](#reply_adverseeventrecords_adverseeventnarrativeitem) | One page of complete [native](/concepts/glossary/#native) rows. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque retained source snapshot. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_AdverseEventNarrativeItem](#reply_adverseeventnarrativeitem), [Reply_AdverseEventRecords_AdverseEventNarrativeItem](#reply_adverseeventrecords_adverseeventnarrativeitem). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_AdverseEventNarrativeItem

Whole unchanged narrative row; oversized rows require a too-large Problem.

| Field | Type | Meaning |
| --- | --- | --- |
| `index` | integer (uint32) | Absolute native narrative index. |
| `kind_code` | string or null | Code for the kind of narrative text from FDA MAUDE's `text_type_code`. Optional. |
| `narrative_id` | string or null | Opaque identifier for the narrative row from FDA MAUDE's `mdr_text_key`. Optional. |
| `patient_sequence` | string or null | Sequence number of the patient row as text from FDA MAUDE's `patient_sequence_number`. Optional. |
| `text` | string or null | Narrative supplied for this event, including an empty string. Optional. |

### Reply_AdverseEventRecords_AdverseEventNarrativeItem

One complete-row page tied to the retained report snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `offset` | integer (uint32) | Native section offset. |
| `records` | list of [Reply_AdverseEventNarrativeItem](#reply_adverseeventnarrativeitem) | Source ordered whole rows. Optional. |
| `total` | integer (uint64) | Complete selected section length, not report or patient count. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
