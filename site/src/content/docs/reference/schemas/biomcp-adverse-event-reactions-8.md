---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-reactions/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-reactions/8."
goal: "Parse the biomcp.adverse-event-reactions/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-reactions/8
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-reactions/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-reactions/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventReactions](#reply_adverseeventreactions). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventReactions

A bounded report section; all rows belong to the exact header and snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact source report identity and version. |
| `reactions` | [Reply_AdverseEventRecords_AdverseEventReaction](#reply_adverseeventrecords_adverseeventreaction) | One page of complete [native](/concepts/glossary/#native) rows. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque retained source snapshot. Optional. |

### Other types in this reply

4 more types appear only in this reply: [Reply_AdverseEventReaction](#reply_adverseeventreaction), [Reply_AdverseEventRecords_AdverseEventReaction](#reply_adverseeventrecords_adverseeventreaction), [Reply_FaersReactionOutcome](#reply_faersreactionoutcome), [Reply_FaersReactionOutcomeMeaning](#reply_faersreactionoutcomemeaning). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_AdverseEventReaction

Independent native reaction row without drug attribution.

| Field | Type | Meaning |
| --- | --- | --- |
| `index` | integer (uint32) | Absolute native reaction index. |
| `outcome` | [Reply_FaersReactionOutcome](#reply_faersreactionoutcome) or null | Reported reaction outcome code and its meaning from FDA FAERS's `reactionoutcome`. Optional. |
| `term` | [Reply_SourceConcept](/reference/schemas/types/#reply_sourceconcept) or null | Source reaction label as a concept from FDA FAERS's `reactionmeddrapt`. Optional. |
| `vocabulary_version` | string or null | Reported MedDRA version for the reaction term as text from FDA FAERS's `reactionmeddraversionpt`. Optional. |

### Reply_AdverseEventRecords_AdverseEventReaction

One complete-row page tied to the retained report snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `offset` | integer (uint32) | Native section offset. |
| `records` | list of [Reply_AdverseEventReaction](#reply_adverseeventreaction) | Source ordered whole rows. Optional. |
| `total` | integer (uint64) | Complete selected section length, not report or patient count. |

### Reply_FaersReactionOutcome

A reaction's outcome code with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `reactionoutcome`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersReactionOutcomeMeaning](#reply_faersreactionoutcomemeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersReactionOutcomeMeaning

Meaning of FDA FAERS's `reactionoutcome` code.

| Value | Meaning |
| --- | --- |
| `recovered` | Code 1: Recovered/resolved. |
| `recovering` | Code 2: Recovering/resolving. |
| `not_recovered` | Code 3: Not recovered/not resolved. |
| `recovered_with_sequelae` | Code 4: Recovered/resolved with sequelae (consequent health issues). |
| `fatal` | Code 5: Fatal. |
| `unknown` | Code 6: Unknown. |
| `unrecognized` | Any other code, including an empty string. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
