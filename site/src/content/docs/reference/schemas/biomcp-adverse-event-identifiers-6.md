---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-identifiers/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-identifiers/6."
goal: "Parse the biomcp.adverse-event-identifiers/6 reply: see what each field
  means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-identifiers/6
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-identifiers/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-identifiers/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventIdentifiers](#reply_adverseeventidentifiers). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventIdentifiers

Exactly one closed named identifier page in its original report snapshot.

One of these forms:

- `section` is `"unii"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `unii` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)).
- `section` is `"rxcui"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `rxcui` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `section` is `"product-ndc"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `product_ndc` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `section` is `"package-ndc"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `package_ndc` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `section` is `"spl-id"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `spl_id` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)).
- `section` is `"spl-set-id"`: A single original identifier array. Fields: `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `spl_set_id` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)).
- `section` is `"application-number"`: A single original identifier array. Fields: `application_number` ([Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords)), `components` (list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel), optional), `header` ([Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader)), `snapshot` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).

### Other types in this reply

One more type appear only in this reply: [Reply_AdverseEventIdentifierRecords](#reply_adverseeventidentifierrecords). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_AdverseEventIdentifierRecords

One selected original identifier array, owned by an absolute drug index.

| Field | Type | Meaning |
| --- | --- | --- |
| `drug_index` | integer (uint32) | Absolute [native](/concepts/glossary/#native) drug-array index within this report snapshot. |
| `offset` | integer (uint32) | Original array offset. |
| `records` | list of string | Published identifier strings without rewriting. Optional. |
| `total` | integer (uint64) | Complete selected array length. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
