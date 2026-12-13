---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-devices/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-devices/8."
goal: "Parse the biomcp.adverse-event-devices/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-devices/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-devices/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-devices/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventDevices](#reply_adverseeventdevices). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventDevices

A bounded report section; all rows belong to the exact header and snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `devices` | [Reply_AdverseEventRecords_AdverseEventDevice](#reply_adverseeventrecords_adverseeventdevice) | One page of complete [native](/concepts/glossary/#native) rows. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact source report identity and version. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque retained source snapshot. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_AdverseEventDevice](#reply_adverseeventdevice), [Reply_AdverseEventRecords_AdverseEventDevice](#reply_adverseeventrecords_adverseeventdevice). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_AdverseEventDevice

Native device fields; administrative addresses are excluded.

| Field | Type | Meaning |
| --- | --- | --- |
| `availability` | string or null | Reported device availability as text from FDA MAUDE's `device_availability`. Optional. |
| `brand_name` | string or null | Trade or proprietary name of the device. Optional. |
| `catalog_number` | string or null | Catalog number for ordering or identifying the device. Optional. |
| `combination_product_flag` | string or null | Indicates whether the reporter identified it as a combination product. Optional. |
| `device_age_text` | string or null | Device age as supplied, including any unit written in the text. Optional. |
| `device_event_id` | string or null | Opaque identifier for the device event from FDA MAUDE's `device_event_key`. Optional. |
| `device_operator` | string or null | Reporter's code for who operated the device. Optional. |
| `expiration_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Reported device expiration date from FDA MAUDE's `expiration_date_of_device`. If parsing fails, this holds the supplied text. Optional. |
| `generic_name` | string or null | Common name of the device as recorded by the reporter. Optional. |
| `implant_flag` | string or null | Reported flag for whether the device was implanted. Optional. |
| `implanted` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Reported implant date or year from FDA MAUDE's `implant_date_year`. If parsing fails, this holds the supplied text. Optional. |
| `index` | integer (uint32) | Absolute native device index. |
| `lot_number` | string or null | Lot or batch number of the device. Optional. |
| `manufacturer` | string or null | Reported name of the device manufacturer from FDA MAUDE's `manufacturer_d_name`. Optional. |
| `manufacturer_evaluation` | string or null | Reported indication of whether the manufacturer evaluated the device from FDA MAUDE's `device_evaluated_by_manufacturer`. Optional. |
| `model_number` | string or null | Manufacturer's model designation for the device. Optional. |
| `other_id` | string or null | Other reported device identifier as text from FDA MAUDE's `other_id_number`. Optional. |
| `product_code` | string or null | Reported device product code from FDA MAUDE's `device_report_product_code`. Optional. |
| `received` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date the device record was received from FDA MAUDE's `date_received`. If parsing fails, this holds the supplied text. Optional. |
| `removal_flag` | string or null | Flag associated with the reported removal date from FDA MAUDE's `date_removed_flag`. Optional. |
| `removed` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Reported removal date or year from FDA MAUDE's `date_removed_year`. If parsing fails, this holds the supplied text. Optional. |
| `sequence` | string or null | Device row sequence number as text from FDA MAUDE's `device_sequence_number`. Optional. |
| `third_party_service_flag` | string or null | Flag indicating reported service by a third party from FDA MAUDE's `serviced_by_3rd_party_flag`. Optional. |
| `udi_di` | string or null | Device identifier portion of the Unique Device Identifier, from FDA MAUDE's `udi_di`. Optional. |
| `udi_public` | string or null | Public Unique Device Identifier text from FDA MAUDE's `udi_public`. Optional. |

### Reply_AdverseEventRecords_AdverseEventDevice

One complete-row page tied to the retained report snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `offset` | integer (uint32) | Native section offset. |
| `records` | list of [Reply_AdverseEventDevice](#reply_adverseeventdevice) | Source ordered whole rows. Optional. |
| `total` | integer (uint64) | Complete selected section length, not report or patient count. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
