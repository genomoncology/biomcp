---
title: Reply of biomcp get drug (biomcp.drug-essential-medicines/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-essential-medicines/2."
goal: "Parse the biomcp.drug-essential-medicines/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-essential-medicines/2
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-essential-medicines/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-essential-medicines/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugEssentialMedicines](#reply_drugessentialmedicines). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugEssentialMedicines

One medicine's listings on the WHO Model List of Essential Medicines, read from the WHO eEML.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What the eEML is and is not: WHO says the PDF lists are the binding versions. Optional. |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | The eEML medicine: its eEML number, name and page. |
| `listings` | [Reply_Section_DrugRecords_DrugEssentialMedicineListing](#reply_section_drugrecords_drugessentialmedicinelisting) | One listing per eEML recommendation (one indication each), in eEML number order; empty<br />when the eEML names the medicine but lists it for nothing. |

### Other types in this reply

4 more types appear only in this reply: [Reply_DrugEssentialMedicineDecision](#reply_drugessentialmedicinedecision), [Reply_DrugEssentialMedicineListing](#reply_drugessentialmedicinelisting), [Reply_DrugRecords_DrugEssentialMedicineListing](#reply_drugrecords_drugessentialmedicinelisting), [Reply_Section_DrugRecords_DrugEssentialMedicineListing](#reply_section_drugrecords_drugessentialmedicinelisting). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_DrugEssentialMedicineDecision

One WHO Expert Committee decision on an essential medicine listing.

| Field | Type | Meaning |
| --- | --- | --- |
| `date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | The decision's date. Optional. |
| `decision` | [Reply_Text](/reference/schemas/types/#reply_text) | The decision as the eEML types it, such as `DecisionToAdd`. |
| `list` | [Reply_Text](/reference/schemas/types/#reply_text) or null | `core` or `complementary`, as for the listing. Optional. |

### Reply_DrugEssentialMedicineListing

One WHO eEML recommendation: a medicine's listing on the Model List of Essential Medicines for one indication.

| Field | Type | Meaning |
| --- | --- | --- |
| `added` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | The earliest Expert Committee decision to add this listing: the edition it was added in. Optional. |
| `alternative_to` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The listed medicine, when the drug asked for is only its therapeutic alternative here. Optional. |
| `alternatives` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Therapeutic alternatives the listing names (the Model List's square box). Optional. |
| `atc` | list of [Reply_Text](/reference/schemas/types/#reply_text) | ATC codes of the listed medicine. Optional. |
| `children` | boolean or null | Whether the listing is also on the EML for children (EMLc). Optional. |
| `committee` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The Expert Committee's recommendation text; omitted when it repeats the listing before it. Optional. |
| `decisions` | list of [Reply_DrugEssentialMedicineDecision](#reply_drugessentialmedicinedecision) | Each distinct Expert Committee decision on this listing, latest first, as the eEML gives them. Optional. |
| `formulations` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Listed formulations and strengths. Optional. |
| `icd11` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The indication's ICD-11 code. Optional. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) | eEML recommendation number. |
| `indication` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Indication, as the eEML names it. Optional. |
| `list` | [Reply_Text](/reference/schemas/types/#reply_text) or null | `core` or `complementary`: which part of the Model List holds this listing; any other eEML value as published. Optional. |
| `section` | [Reply_Text](/reference/schemas/types/#reply_text) or null | EML section, numbered as the Model List numbers it. Optional. |
| `status` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The eEML's status for this indication, as published, such as `AddedToEml`. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) | The recommendation's eEML page. |

### Reply_DrugRecords_DrugEssentialMedicineListing

One bounded [native](/concepts/glossary/#native) row page, without fabricating an unknown total.

| Field | Type | Meaning |
| --- | --- | --- |
| `content_revision` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Revision BioMCP computed for the downloaded file it read, `sha256:` and the file's digest,<br />for a publisher that states no version; never a version the publisher states. Optional. |
| `offset` | integer (uint32) | Source row offset. |
| `records` | list of [Reply_DrugEssentialMedicineListing](#reply_drugessentialmedicinelisting) | Native source rows in order. Optional. |
| `retrieved` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | Actual retrieval date, never substituted for source revision. Optional. |
| `total` | integer or null | Native total only when supplied. Optional. |
| `truncated` | boolean or null | Native source truncation indicator. Optional. |
| `updated` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date the publisher released that database version. Optional. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Publisher's database release number, such as 50.0. Optional. |

### Reply_Section_DrugRecords_DrugEssentialMedicineListing

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_DrugRecords_DrugEssentialMedicineListing](#reply_drugrecords_drugessentialmedicinelisting)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
