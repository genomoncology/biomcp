---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-faers-card/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-faers-card/9."
goal: "Parse the biomcp.adverse-event-faers-card/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-faers-card/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-faers-card/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-faers-card/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventFaersCard](#reply_adverseeventfaerscard). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventFaersCard

FAERS card with [native](/concepts/glossary/#native) report-level facts and independent collection lengths.

| Field | Type | Meaning |
| --- | --- | --- |
| `available_sections` | list of [Reply_AdverseEventSection](/reference/schemas/types/#reply_adverseeventsection) | Named sections available in this report. Optional. |
| `case_event_date` | string or null | Unchanged text of FDA FAERS's `patient.summary.narrativeincludeclinical`; openFDA fills it with the case event date only, and its public data carries no case narrative. Optional. |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `drug_count` | integer (uint32) | Actual drug-array length, never count bucket. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact selected report identity. |
| `latest_received` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date the latest information was received from FDA FAERS's `receiptdate`. If parsing fails, this holds the supplied text. Optional. |
| `latest_received_format` | string or null | E2B format code for the latest receipt date as text from FDA FAERS's `receiptdateformat`. Optional. |
| `patient` | [Reply_FaersPatient](#reply_faerspatient) or null | Patient's age at onset, sex and weight, when supplied. Optional. |
| `reaction_count` | integer (uint32) | Actual reaction-array length, never causal pairs. |
| `received` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date first received, preserving its reported precision from FDA FAERS's `receivedate`. Optional. |
| `received_format` | string or null | E2B format code for the first receipt date as text from FDA FAERS's `receivedateformat`. Optional. |
| `report_id` | [Reply_ReportId](/reference/schemas/types/#reply_reportid) | Opaque report identifier from FDA FAERS's `safetyreportid`. |
| `report_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact successful source request URL, never guessed. |
| `report_version` | string or null | Not present on the card; `header.version` carries this value. Optional. |
| `reporter` | [Reply_FaersReporter](#reply_faersreporter) or null | Details about the primary reporter from FDA FAERS's `primarysource`. Optional. |
| `serious` | [Reply_FaersSerious](/reference/schemas/types/#reply_faersserious) or null | Not present on the card; `header.serious` carries this value. Optional. |
| `seriousness` | [Reply_FaersSeriousness](#reply_faersseriousness) or null | Separate flags for the outcomes used to report seriousness. Optional. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque checked retained-report snapshot identity. Optional. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher overview, never a next step. |
| `transmitted` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date the report was transmitted from FDA FAERS's `transmissiondate`. If parsing fails, this holds the supplied text. Optional. |
| `transmitted_format` | string or null | E2B format code for the transmission date as text from FDA FAERS's `transmissiondateformat`. Optional. |

### Other types in this reply

12 more types appear only in this reply: [Reply_FaersAgeUnit](#reply_faersageunit), [Reply_FaersAgeUnitMeaning](#reply_faersageunitmeaning), [Reply_FaersPatient](#reply_faerspatient), [Reply_FaersQualification](#reply_faersqualification), [Reply_FaersQualificationMeaning](#reply_faersqualificationmeaning), [Reply_FaersReporter](#reply_faersreporter), [Reply_FaersSeriousness](#reply_faersseriousness), [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag), [Reply_FaersSeriousnessStatus](#reply_faersseriousnessstatus), [Reply_FaersSex](#reply_faerssex), [Reply_FaersSexMeaning](#reply_faerssexmeaning), [Reply_WithUnit_FiniteNumber_FaersAgeUnit](#reply_withunit_finitenumber_faersageunit). Open the list below to read their fields.

<details>
<summary>Fields of the 12 other types</summary>

### Reply_FaersAgeUnit

The unit code of the patient's age at onset with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `patientonsetageunit`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersAgeUnitMeaning](#reply_faersageunitmeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersAgeUnitMeaning

Meaning of FDA FAERS's `patientonsetageunit` code.

| Value | Meaning |
| --- | --- |
| `decade` | Code 800: Decade. |
| `year` | Code 801: Year. |
| `month` | Code 802: Month. |
| `week` | Code 803: Week. |
| `day` | Code 804: Day. |
| `hour` | Code 805: Hour. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_FaersPatient

Patient age at onset, sex and weight as recorded independently in the report.

| Field | Type | Meaning |
| --- | --- | --- |
| `age` | [Reply_WithUnit_FiniteNumber_FaersAgeUnit](#reply_withunit_finitenumber_faersageunit) or null | Numeric age at onset with the reported unit code and its meaning from FDA FAERS's `patientonsetage` and `patientonsetageunit`. Optional. |
| `sex` | [Reply_FaersSex](#reply_faerssex) or null | Reported sex code and its meaning from FDA FAERS's `patientsex`, retaining an empty code. Optional. |
| `weight` | string or null | Patient weight in kilograms as text from FDA FAERS's `patientweight`. Optional. |

### Reply_FaersQualification

The primary reporter's qualification code with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `primarysource.qualification`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersQualificationMeaning](#reply_faersqualificationmeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersQualificationMeaning

Meaning of FDA FAERS's `primarysource.qualification` code.

| Value | Meaning |
| --- | --- |
| `physician` | Code 1: Physician. |
| `pharmacist` | Code 2: Pharmacist. |
| `other_health_professional` | Code 3: Other health professional. |
| `lawyer` | Code 4: Lawyer. |
| `consumer` | Code 5: Consumer or non-health professional. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_FaersReporter

Source reporter fields; qualification may be absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `country` | string or null | Reporter's country code as text, retaining empty strings from FDA FAERS's `reportercountry`. Optional. |
| `qualification` | [Reply_FaersQualification](#reply_faersqualification) or null | Reporter qualification code and its meaning from FDA FAERS's `qualification`, including an empty code. Optional. |

### Reply_FaersSeriousness

Independent overlapping report-level flags; no CTCAE or reaction-outcome conversion.

| Field | Type | Meaning |
| --- | --- | --- |
| `congenital_anomaly` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for a reported congenital anomaly from FDA FAERS's `seriousnesscongenitalanomali`. Optional. |
| `death` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported death from FDA FAERS's `seriousnessdeath`. Optional. |
| `disability` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported disability from FDA FAERS's `seriousnessdisabling`. Optional. |
| `hospitalization` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported hospitalization from FDA FAERS's `seriousnesshospitalization`. Optional. |
| `life_threatening` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for a reported life-threatening event from FDA FAERS's `seriousnesslifethreatening`. Optional. |
| `other` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for another reported serious outcome from FDA FAERS's `seriousnessother`. Optional. |

### Reply_FaersSeriousnessFlag

A FAERS seriousness flag with its original code and meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original FAERS flag string, including an empty or unrecognized string. |
| `status` | [Reply_FaersSeriousnessStatus](#reply_faersseriousnessstatus) | Meaning assigned to the code, including an unrecognized status. |

### Reply_FaersSeriousnessStatus

Meaning of an individual FAERS seriousness flag.

| Value | Meaning |
| --- | --- |
| `recorded` | Code 1 records the outcome. |
| `not_recorded` | Code 2 leaves the outcome unrecorded. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_FaersSex

The patient's sex code with its published meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original code from FDA FAERS's `patientsex`, including an empty or unrecognized string. |
| `meaning` | [Reply_FaersSexMeaning](#reply_faerssexmeaning) | Meaning openFDA publishes for the code, or `unrecognized` for a code outside its list. |

### Reply_FaersSexMeaning

Meaning of FDA FAERS's `patientsex` code.

| Value | Meaning |
| --- | --- |
| `unknown` | Code 0: Unknown. |
| `male` | Code 1: Male. |
| `female` | Code 2: Female. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_WithUnit_FiniteNumber_FaersAgeUnit

A source number with its explicitly stated unit; missing units stay absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `unit` | [Reply_FaersAgeUnit](#reply_faersageunit) or null | Publisher unit or code, without conversion or inference. Optional. |
| `value` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) | Unchanged numeric source value. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
