---
title: Reply of biomcp get trial (biomcp.nci-trial-cards/15)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get trial: the
  fields of schema biomcp.nci-trial-cards/15."
goal: "Parse the biomcp.nci-trial-cards/15 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.nci-trial-cards/15
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get trial`](/reference/commands/get-trial/) replies with `schema` set to `biomcp.nci-trial-cards/15`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.nci-trial-cards/15` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_NciTrialCards](#reply_ncitrialcards). `query` holds [Reply_TrialGet](/reference/schemas/types/#reply_trialget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_NciTrialCards

Independent exact NCI answers in caller order.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | string | Publisher attribution. |
| `items` | list of [Reply_NciTrialItem](#reply_ncitrialitem) | One independent answer per requested identity. Optional. |

### Other types in this reply

19 more types appear only in this reply: [Reply_NciArmRecord](#reply_nciarmrecord), [Reply_NciEligibilityPage](#reply_ncieligibilitypage), [Reply_NciTrialItem](#reply_ncitrialitem), [Reply_NciTrialSections](#reply_ncitrialsections), [Reply_Section_NciEligibilityPage](#reply_section_ncieligibilitypage), [Reply_Section_NciTextPage](#reply_section_ncitextpage), [Reply_Section_TrialRecords_NciArmRecord](#reply_section_trialrecords_nciarmrecord), [Reply_Section_TrialRecords_TrialCodedOutcome](#reply_section_trialrecords_trialcodedoutcome), [Reply_Section_TrialRecords_TrialDisease](#reply_section_trialrecords_trialdisease), [Reply_TrialCodedArm](#reply_trialcodedarm), [Reply_TrialCodedOutcome](#reply_trialcodedoutcome), [Reply_TrialCriterion](#reply_trialcriterion), [Reply_TrialDisease](#reply_trialdisease), [Reply_TrialInterventionConcept](#reply_trialinterventionconcept), [Reply_TrialRecords_NciArmRecord](#reply_trialrecords_nciarmrecord), [Reply_TrialRecords_TrialCodedOutcome](#reply_trialrecords_trialcodedoutcome), [Reply_TrialRecords_TrialCriterion](#reply_trialrecords_trialcriterion), [Reply_TrialRecords_TrialDisease](#reply_trialrecords_trialdisease), [Reply_TrialStructuredEligibility](#reply_trialstructuredeligibility). Open the list below to read their fields.

<details>
<summary>Fields of the 19 other types</summary>

### Reply_NciArmRecord

A record position preserves every arm/intervention relationship without invented identity.

One of these forms:

- `record` is `"arm"`: Original arm header, followed by its intervention rows. Fields: `arm_index` (integer (uint32)), `data` ([Reply_TrialCodedArm](#reply_trialcodedarm)).
- `record` is `"intervention"`: Original intervention and its unchanged parent position. Fields: `arm_index` (integer (uint32)), `data` ([Reply_TrialInterventionConcept](#reply_trialinterventionconcept)), `index` (integer (uint32)).

### Reply_NciEligibilityPage

[Native](/concepts/glossary/#native) eligibility fields and whole unclassified criteria.

| Field | Type | Meaning |
| --- | --- | --- |
| `structured` | [Reply_TrialStructuredEligibility](#reply_trialstructuredeligibility) or null | Source structured bounds and sex, without interpretation. Optional. |
| `unstructured` | [Reply_TrialRecords_TrialCriterion](#reply_trialrecords_trialcriterion) | Whole source criteria in original order. |

### Reply_NciTrialItem

An exact NCI card and its source state.

| Field | Type | Meaning |
| --- | --- | --- |
| `card` | [Reply_NciTrial](/reference/schemas/types/#reply_ncitrial) or null | Native source card, absent after failure or confirmed absence. Optional. |
| `fetched` | integer or null | Original reply retrieval time. Optional. |
| `input` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | Exact caller identity. |
| `more` | list of [Reply_TrialSection](/reference/schemas/types/#reply_trialsection) | Proven sections omitted from this request. Optional. |
| `sections` | [Reply_NciTrialSections](#reply_ncitrialsections) or null | Explicitly requested, source-native sections. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | Independent retrieval state. |
| `unsupported_sections` | list of [Reply_TrialSection](/reference/schemas/types/#reply_trialsection) | Requested sections without proven public-tier support. Optional. |

### Reply_NciTrialSections

Independently paged native collections from one immutable source record.

| Field | Type | Meaning |
| --- | --- | --- |
| `arms` | [Reply_Section_TrialRecords_NciArmRecord](#reply_section_trialrecords_nciarmrecord) or null | Arm headers and their attached intervention records. Optional. |
| `diseases` | [Reply_Section_TrialRecords_TrialDisease](#reply_section_trialrecords_trialdisease) or null | Every source disease concept in unchanged order. Optional. |
| `eligibility` | [Reply_Section_NciEligibilityPage](#reply_section_ncieligibilitypage) or null | Source criteria and structured eligibility. Optional. |
| `outcomes` | [Reply_Section_TrialRecords_TrialCodedOutcome](#reply_section_trialrecords_trialcodedoutcome) or null | Outcomes in BioMCP's shared trial fields, each keeping the registry's own collection code. Optional. |
| `summary` | [Reply_Section_NciTextPage](#reply_section_ncitextpage) or null | Complete native summary with character continuations. Optional. |

### Reply_Section_NciEligibilityPage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_NciEligibilityPage](#reply_ncieligibilitypage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_NciTextPage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_NciTextPage](/reference/schemas/types/#reply_ncitextpage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_NciArmRecord

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_NciArmRecord](#reply_trialrecords_nciarmrecord)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialCodedOutcome

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialCodedOutcome](#reply_trialrecords_trialcodedoutcome)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialDisease

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialDisease](#reply_trialrecords_trialdisease)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_TrialCodedArm

A registry arm with its published plain-text description; an arm type outside the listed kinds is kept as published.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | string or null | Registry description of the arm in its published plain text. Optional. |
| `kind` | [Reply_TrialArmKind](/reference/schemas/types/#reply_trialarmkind) or null | Registry category of the arm, such as experimental or active comparator. Optional. |
| `label` | string or null | Exact arm label. Optional. |
| `unlisted_kind` | string or null | Registry arm type that is not one of the listed kinds, kept as published while kind<br />stays empty. Optional. |

### Reply_TrialCodedOutcome

A registered outcome with the registry's own code for its collection, such as OTHER_PRE_SPECIFIED for an other outcome; a missing or new code never drops the outcome.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | string or null | Registry explanation of how the outcome is measured, in its published plain text. Optional. |
| `kind` | [Reply_TrialOutcomeKind](/reference/schemas/types/#reply_trialoutcomekind) or null | Primary, secondary or other collection; empty when the registry code is missing or<br />not one of those. Optional. |
| `kind_code` | string or null | Registry spelling of the collection code, kept whether or not it was read as a kind. Optional. |
| `measure` | string or null | Name of the outcome or endpoint measured in the trial. Optional. |
| `time_frame` | string or null | When the outcome is assessed, in the registry's original wording. Optional. |

### Reply_TrialCriterion

One whole eligibility criterion; the registry supplies its inclusion marker.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | string or null | Whole criterion wording, preserving every character. Optional. |
| `display_order` | integer or null | Position the registry gives the criterion when it is displayed. Optional. |
| `inclusion` | boolean or null | True for an inclusion criterion and false for an exclusion criterion. Optional. |

### Reply_TrialDisease

A disease concept the registry attaches to a trial, with its coding markers.

| Field | Type | Meaning |
| --- | --- | --- |
| `inclusion` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Registry coding marker for this concept, such as TRIAL or TREE, kept without<br />interpretation. Optional. |
| `lead` | boolean or null | Whether the registry marks this disease as the trial's lead disease. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Disease or condition name as the registry lists it. Optional. |
| `ncit_id` | [Reply_NcitId](/reference/schemas/types/#reply_ncitid) | NCI Thesaurus concept that identifies the disease. |
| `parents` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Immediate parent concepts in the registry's disease hierarchy. Optional. |
| `synonyms` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Alternative disease names the registry lists. Optional. |
| `type` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Registry categories of the concept, such as maintype, subtype or stage. Optional. |

### Reply_TrialInterventionConcept

An intervention concept attached to one trial arm, with its NCI Thesaurus identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `category` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Registry grouping of the concept, such as agent or agent category. Optional. |
| `description` | string or null | Registry explanation of what the intervention involves. Optional. |
| `inclusion` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Registry coding marker for this concept, such as TRIAL or TREE, kept without<br />interpretation. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Intervention name as the registry lists it. Optional. |
| `ncit_id` | [Reply_NcitId](/reference/schemas/types/#reply_ncitid) | NCI Thesaurus concept that identifies the intervention. |
| `parents` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Immediate parent concepts in the registry's intervention hierarchy. Optional. |
| `synonyms` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Alternative intervention names the registry lists. Optional. |
| `type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Registry category of the intervention, such as Drug or Procedure/Surgery. Optional. |

### Reply_TrialRecords_NciArmRecord

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_NciArmRecord](#reply_nciarmrecord) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialCodedOutcome

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialCodedOutcome](#reply_trialcodedoutcome) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialCriterion

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialCriterion](#reply_trialcriterion) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialDisease

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialDisease](#reply_trialdisease) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialStructuredEligibility

Structured eligibility with the registry's numeric age limits; sentinel ages such as 999 Years stay as published.

| Field | Type | Meaning |
| --- | --- | --- |
| `criteria` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | Original criteria text without heading interpretation. Optional. |
| `healthy_volunteers` | boolean or null | Registry healthy volunteer flag. Optional. |
| `maximum_age` | [Reply_TrialAgeBound](/reference/schemas/types/#reply_trialagebound) or null | Registry maximum age. Optional. |
| `maximum_age_in_years` | [Reply_WithUnit_FiniteNumber_Text](/reference/schemas/types/#reply_withunit_finitenumber_text) or null | Maximum age the registry converted to years. Optional. |
| `maximum_age_number` | [Reply_WithUnit_FiniteNumber_Text](/reference/schemas/types/#reply_withunit_finitenumber_text) or null | Maximum age as a number with the registry's unit. Optional. |
| `minimum_age` | [Reply_TrialAgeBound](/reference/schemas/types/#reply_trialagebound) or null | Registry minimum age. Optional. |
| `minimum_age_in_years` | [Reply_WithUnit_FiniteNumber_Text](/reference/schemas/types/#reply_withunit_finitenumber_text) or null | Minimum age the registry converted to years. Optional. |
| `minimum_age_number` | [Reply_WithUnit_FiniteNumber_Text](/reference/schemas/types/#reply_withunit_finitenumber_text) or null | Minimum age as a number with the registry's unit. Optional. |
| `sex` | [Reply_TrialSex](/reference/schemas/types/#reply_trialsex) or null | Registry sex restriction. Optional. |
| `unlisted_sex` | string or null | Registry sex restriction outside ALL, FEMALE and MALE, kept as published while sex<br />stays empty. Optional. |

</details>

## Next

[`biomcp get trial`](/reference/commands/get-trial/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
