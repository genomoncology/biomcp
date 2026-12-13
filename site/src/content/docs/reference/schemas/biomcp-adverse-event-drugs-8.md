---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-drugs/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-drugs/8."
goal: "Parse the biomcp.adverse-event-drugs/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-drugs/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-drugs/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-drugs/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventDrugs](#reply_adverseeventdrugs). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventDrugs

A bounded report section; all rows belong to the exact header and snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `drugs` | [Reply_AdverseEventRecords_AdverseEventDrug](#reply_adverseeventrecords_adverseeventdrug) | One page of complete [native](/concepts/glossary/#native) rows. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact source report identity and version. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque retained source snapshot. Optional. |

### Other types in this reply

8 more types appear only in this reply: [Reply_AdverseEventDrug](#reply_adverseeventdrug), [Reply_AdverseEventIdentityCounts](#reply_adverseeventidentitycounts), [Reply_AdverseEventRecords_AdverseEventDrug](#reply_adverseeventrecords_adverseeventdrug), [Reply_FaersActionTaken](#reply_faersactiontaken), [Reply_FaersActionTakenMeaning](#reply_faersactiontakenmeaning), [Reply_FaersDrugRole](#reply_faersdrugrole), [Reply_FaersDrugRoleMeaning](#reply_faersdrugrolemeaning), [Reply_FaersIdentifiers](#reply_faersidentifiers). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_AdverseEventDrug

One absolute native drug row without its unbounded identifier arrays.

| Field | Type | Meaning |
| --- | --- | --- |
| `action_taken` | [Reply_FaersActionTaken](#reply_faersactiontaken) or null | Reported action taken with the drug, as a code and its meaning from FDA FAERS's `actiondrug`. Optional. |
| `additional_information` | string or null | Additional drug information code as text from FDA FAERS's `drugadditional`. Optional. |
| `administration_route` | string or null | Route of administration code as text from FDA FAERS's `drugadministrationroute`. Optional. |
| `authorization_number` | string or null | Reported drug authorization number as text from FDA FAERS's `drugauthorizationnumb`. Optional. |
| `batch_number` | string or null | Reported batch number as text from FDA FAERS's `drugbatchnumb`. Optional. |
| `cumulative_dose` | string or null | Reported cumulative dose as text from FDA FAERS's `drugcumulativedosagenumb`. Optional. |
| `cumulative_dose_unit` | string or null | Unit code for the cumulative dose as text from FDA FAERS's `drugcumulativedosageunit`. Optional. |
| `dosage_text` | string or null | Free text describing the dose from FDA FAERS's `drugdosagetext`. Optional. |
| `dose_form` | string or null | Reported dosage form as text from FDA FAERS's `drugdosageform`. Optional. |
| `dose_interval_definition` | string or null | Reported definition of the dose interval as text from FDA FAERS's `drugintervaldosagedefinition`. Optional. |
| `dose_interval_unit_number` | string or null | Reported number of units in the dose interval as text from FDA FAERS's `drugintervaldosageunitnumb`. Optional. |
| `end_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date drug use ended from FDA FAERS's `drugenddate`. If parsing fails, this holds the supplied text. Optional. |
| `end_date_format` | string or null | E2B format code for the end date as text from FDA FAERS's `drugenddateformat`. Optional. |
| `identifiers` | [Reply_FaersIdentifiers](#reply_faersidentifiers) or null | Harmonized identifier lists attached to this drug row from FDA FAERS's `openfda`. Optional. |
| `identity_counts` | [Reply_AdverseEventIdentityCounts](#reply_adverseeventidentitycounts) | Sizes only; original lists live behind named pages. |
| `index` | integer (uint32) | Absolute native array index. |
| `indication` | string or null | Reported reason for using the drug as text from FDA FAERS's `drugindication`. Optional. |
| `product_name` | string or null | Reported medicinal product name as text from FDA FAERS's `medicinalproduct`. Optional. |
| `readministration_result` | string or null | Reported recurrence code after giving the drug again from FDA FAERS's `drugrecurreadministration`. Optional. |
| `role` | [Reply_FaersDrugRole](#reply_faersdrugrole) or null | Code for the drug's reported role and its meaning from FDA FAERS's `drugcharacterization`. Optional. |
| `separate_dose_count` | string or null | Reported number of separate doses as text from FDA FAERS's `drugseparatedosagenumb`. Optional. |
| `start_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date drug use started from FDA FAERS's `drugstartdate`. If parsing fails, this holds the supplied text. Optional. |
| `start_date_format` | string or null | E2B format code for the start date as text from FDA FAERS's `drugstartdateformat`. Optional. |
| `structured_dose` | string or null | Reported structured dose amount as text from FDA FAERS's `drugstructuredosagenumb`. Optional. |
| `structured_dose_unit` | string or null | Unit code for the structured dose as text from FDA FAERS's `drugstructuredosageunit`. Optional. |
| `treatment_duration` | string or null | Reported length of treatment as text from FDA FAERS's `drugtreatmentduration`. Optional. |
| `treatment_duration_unit` | string or null | Unit code for the length of treatment as text from FDA FAERS's `drugtreatmentdurationunit`. Optional. |

### Reply_AdverseEventIdentityCounts

Lengths of present native harmonized lists; missing stays absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `application_number` | integer or null | Actual native application_number list length. Optional. |
| `package_ndc` | integer or null | Actual native package_ndc list length. Optional. |
| `product_ndc` | integer or null | Actual native product_ndc list length. Optional. |
| `rxcui` | integer or null | Actual native rxcui list length. Optional. |
| `spl_id` | integer or null | Actual native spl_id list length. Optional. |
| `spl_set_id` | integer or null | Actual native spl_set_id list length. Optional. |
| `unii` | integer or null | Actual native unii list length. Optional. |

### Reply_AdverseEventRecords_AdverseEventDrug

One complete-row page tied to the retained report snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `offset` | integer (uint32) | Native section offset. |
| `records` | list of [Reply_AdverseEventDrug](#reply_adverseeventdrug) | Source ordered whole rows. Optional. |
| `total` | integer (uint64) | Complete selected section length, not report or patient count. |

### Reply_FaersActionTaken

The code for the action taken with a drug, with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `actiondrug`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersActionTakenMeaning](#reply_faersactiontakenmeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersActionTakenMeaning

Meaning of FDA FAERS's `actiondrug` code.

| Value | Meaning |
| --- | --- |
| `drug_withdrawn` | Code 1: Drug withdrawn. |
| `dose_reduced` | Code 2: Dose reduced. |
| `dose_increased` | Code 3: Dose increased. |
| `dose_not_changed` | Code 4: Dose not changed. |
| `unknown` | Code 5: Unknown. |
| `not_applicable` | Code 6: Not applicable. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_FaersDrugRole

The reporter's role code for a drug with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `drugcharacterization`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersDrugRoleMeaning](#reply_faersdrugrolemeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersDrugRoleMeaning

Meaning of FDA FAERS's `drugcharacterization` code.

| Value | Meaning |
| --- | --- |
| `suspect` | Code 1: Suspect (the drug was considered by the reporter to be the cause). |
| `concomitant` | Code 2: Concomitant (the drug was reported as being taken along with the suspect drug). |
| `interacting` | Code 3: Interacting (the drug was considered by the reporter to have interacted with the suspect drug). |
| `unrecognized` | Any other code, including an empty string. |

### Reply_FaersIdentifiers

Only the seven reviewed harmonized identifier collections; no administered-product inference.

| Field | Type | Meaning |
| --- | --- | --- |
| `application_number` | list of string or null | FDA application numbers in source order. An absent list differs from an empty one. Optional. |
| `package_ndc` | list of string or null | Package National Drug Codes in source order. An absent list differs from an empty one. Optional. |
| `product_ndc` | list of string or null | Product National Drug Codes in source order. An absent list differs from an empty one. Optional. |
| `rxcui` | list of string or null | RxNorm concept identifiers in source order. An absent list differs from an empty one. Optional. |
| `spl_id` | list of string or null | Structured Product Labeling document identifiers in source order. An absent list differs from an empty one. Optional. |
| `spl_set_id` | list of string or null | Structured Product Labeling set identifiers in source order. An absent list differs from an empty one. Optional. |
| `unii` | list of string or null | Unique Ingredient Identifiers in source order. An absent list differs from an empty one. Optional. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
