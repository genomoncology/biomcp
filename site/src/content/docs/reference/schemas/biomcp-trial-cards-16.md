---
title: Reply of biomcp get trial (biomcp.trial-cards/16)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get trial: the
  fields of schema biomcp.trial-cards/16."
goal: "Parse the biomcp.trial-cards/16 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.trial-cards/16
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get trial`](/reference/commands/get-trial/) replies with `schema` set to `biomcp.trial-cards/16`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.trial-cards/16` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_TrialCards](#reply_trialcards). `query` holds [Reply_TrialGet](/reference/schemas/types/#reply_trialget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_TrialCards

Trial answers in original input order, retaining independent states.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | string | Publisher attribution and scope. |
| `items` | list of [Reply_TrialCardItem](#reply_trialcarditem) | One answer per requested input, including absence and failure. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | Registry processing timestamp, distinct from each study's update and fetch times. Optional. |

### Other types in this reply

60 more types appear only in this reply: [Reply_Section_TrialEligibilityPage](#reply_section_trialeligibilitypage), [Reply_Section_TrialRecords_TrialArmRecord](#reply_section_trialrecords_trialarmrecord), [Reply_Section_TrialRecords_TrialContactRecord](#reply_section_trialrecords_trialcontactrecord), [Reply_Section_TrialRecords_TrialDocument](#reply_section_trialrecords_trialdocument), [Reply_Section_TrialRecords_TrialLocation](#reply_section_trialrecords_triallocation), [Reply_Section_TrialRecords_TrialOutcome](#reply_section_trialrecords_trialoutcome), [Reply_Section_TrialRecords_TrialReference](#reply_section_trialrecords_trialreference), [Reply_Section_TrialRecords_TrialResultRecord](#reply_section_trialrecords_trialresultrecord), [Reply_Section_TrialResultsPage](#reply_section_trialresultspage), [Reply_TrialAdverseEvents](#reply_trialadverseevents), [Reply_TrialArmRecord](#reply_trialarmrecord), [Reply_TrialBaseline](#reply_trialbaseline), [Reply_TrialBaselineMeasure](#reply_trialbaselinemeasure), [Reply_TrialCardItem](#reply_trialcarditem), [Reply_TrialContact](#reply_trialcontact), [Reply_TrialContactRecord](#reply_trialcontactrecord), [Reply_TrialContactRole](#reply_trialcontactrole), [Reply_TrialEligibilityAgeScope](#reply_trialeligibilityagescope), [Reply_TrialEligibilityArm](#reply_trialeligibilityarm), [Reply_TrialEligibilityPage](#reply_trialeligibilitypage), [Reply_TrialEnrollment](#reply_trialenrollment), [Reply_TrialEvent](#reply_trialevent), [Reply_TrialEventGroup](#reply_trialeventgroup), [Reply_TrialEventStats](#reply_trialeventstats), [Reply_TrialFlowAchievement](#reply_trialflowachievement), [Reply_TrialFlowDrop](#reply_trialflowdrop), [Reply_TrialFlowMilestone](#reply_trialflowmilestone), [Reply_TrialFlowPeriod](#reply_trialflowperiod), [Reply_TrialFlowReason](#reply_trialflowreason), [Reply_TrialIntervention](#reply_trialintervention), [Reply_TrialInterventionKind](#reply_trialinterventionkind), [Reply_TrialItemFailure](#reply_trialitemfailure), [Reply_TrialLocation](#reply_triallocation), [Reply_TrialOfficial](#reply_trialofficial), [Reply_TrialOfficialRole](#reply_trialofficialrole), [Reply_TrialOutcome](#reply_trialoutcome), [Reply_TrialParticipantFlow](#reply_trialparticipantflow), [Reply_TrialPostedCard](#reply_trialpostedcard), [Reply_TrialPostedOutcome](#reply_trialpostedoutcome), [Reply_TrialRecords_TrialArmRecord](#reply_trialrecords_trialarmrecord), [Reply_TrialRecords_TrialContactRecord](#reply_trialrecords_trialcontactrecord), [Reply_TrialRecords_TrialDocument](#reply_trialrecords_trialdocument), [Reply_TrialRecords_TrialLocation](#reply_trialrecords_triallocation), [Reply_TrialRecords_TrialOutcome](#reply_trialrecords_trialoutcome), [Reply_TrialRecords_TrialReference](#reply_trialrecords_trialreference), [Reply_TrialRecords_TrialResultRecord](#reply_trialrecords_trialresultrecord), [Reply_TrialReference](#reply_trialreference), [Reply_TrialReferenceKind](#reply_trialreferencekind), [Reply_TrialRemainingOutcome](#reply_trialremainingoutcome), [Reply_TrialRemainingOutcomes](#reply_trialremainingoutcomes), [Reply_TrialResultAnalysis](#reply_trialresultanalysis), [Reply_TrialResultCategory](#reply_trialresultcategory), [Reply_TrialResultClass](#reply_trialresultclass), [Reply_TrialResultCount](#reply_trialresultcount), [Reply_TrialResultDenominator](#reply_trialresultdenominator), [Reply_TrialResultGroup](#reply_trialresultgroup), [Reply_TrialResultMeasurement](#reply_trialresultmeasurement), [Reply_TrialResultRecord](#reply_trialresultrecord), [Reply_TrialResultsPage](#reply_trialresultspage), [Reply_TrialSections](#reply_trialsections). Open the list below to read their fields.

<details>
<summary>Fields of the 60 other types</summary>

### Reply_Section_TrialEligibilityPage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialEligibilityPage](#reply_trialeligibilitypage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialArmRecord

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialArmRecord](#reply_trialrecords_trialarmrecord)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialContactRecord

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialContactRecord](#reply_trialrecords_trialcontactrecord)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialDocument

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialDocument](#reply_trialrecords_trialdocument)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialLocation

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialLocation](#reply_trialrecords_triallocation)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialOutcome

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialOutcome](#reply_trialrecords_trialoutcome)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialReference

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialReference](#reply_trialrecords_trialreference)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialRecords_TrialResultRecord

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialRecords_TrialResultRecord](#reply_trialrecords_trialresultrecord)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_TrialResultsPage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialResultsPage](#reply_trialresultspage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_TrialAdverseEvents

How the trial collected adverse events, stated once for all event records.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | string or null | Registry description of how adverse events were defined or collected. Optional. |
| `frequencyThreshold` | string or null | Frequency in percent above which other adverse events were reported, as written. Optional. |
| `timeFrame` | string or null | Period over which adverse events were collected, in the registry's words. Optional. |

### Reply_TrialArmRecord

Source arm rows followed by source intervention rows, each in its [native](/concepts/glossary/#native) order.

One of these forms:

- `record` is `"arm"`: Original arm with its intervention names. Fields: `data` ([Reply_TrialArm](/reference/schemas/types/#reply_trialarm)).
- `record` is `"intervention"`: Original intervention with aliases and arm labels. Fields: `data` ([Reply_TrialIntervention](#reply_trialintervention)).

### Reply_TrialBaseline

Baseline analysis population; its groups and measures are records of their own.

| Field | Type | Meaning |
| --- | --- | --- |
| `denoms` | list of [Reply_TrialResultDenominator](#reply_trialresultdenominator) | Number analyzed at baseline in each group, by unit. Optional. |
| `populationDescription` | string or null | Who was analyzed at baseline, in the registry's words. Optional. |
| `typeUnitsAnalyzed` | string or null | Units analyzed when they are not participants, such as eyes or lesions. Optional. |

### Reply_TrialBaselineMeasure

One baseline characteristic, such as age or sex, with its values by group; values are never recomputed.

| Field | Type | Meaning |
| --- | --- | --- |
| `calculatePct` | boolean or null | Whether the registry asks for percentages to be shown beside counts. Optional. |
| `classes` | list of [Reply_TrialResultClass](#reply_trialresultclass) | Rows of reported values, each with its own categories. Optional. |
| `denomUnitsSelected` | string or null | Unit the registry selected for this characteristic's denominators. Optional. |
| `denoms` | list of [Reply_TrialResultDenominator](#reply_trialresultdenominator) | Number analyzed in each group for this characteristic, by unit. Optional. |
| `description` | string or null | Registry description of the characteristic. Optional. |
| `dispersionType` | string or null | Kind of spread reported with the values, such as a standard deviation. Optional. |
| `paramType` | string or null | Kind of value reported, such as a count, a mean or a median. Optional. |
| `populationDescription` | string or null | Who was analyzed for this characteristic, when it differs from the baseline<br />population. Optional. |
| `title` | string or null | Title of the characteristic. Optional. |
| `unitOfMeasure` | string or null | Unit of the reported values. Optional. |

### Reply_TrialCardItem

Result for one exact requested NCT identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `card` | [Reply_TrialPostedCard](#reply_trialpostedcard) or null | Source card, absent after confirmed 404 or failed lookup. Optional. |
| `failure` | [Reply_TrialItemFailure](#reply_trialitemfailure) or null | Why a failed item carries no card, as a whole failed reply would say it; absent otherwise. Optional. |
| `fetched` | integer or null | Original record retrieval timestamp. Optional. |
| `input` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | Exact requested identity. |
| `more` | list of [Reply_TrialSection](/reference/schemas/types/#reply_trialsection) | Available sections omitted from this request. Optional. |
| `sections` | [Reply_TrialSections](#reply_trialsections) or null | Explicitly requested source sections. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | Independent resolution state. |

### Reply_TrialContact

A registry contact with its source role and original contact details.

| Field | Type | Meaning |
| --- | --- | --- |
| `email` | string or null | Source email address. Optional. |
| `name` | string or null | Name of the person or office listed as the study contact. Optional. |
| `phone` | string or null | Source telephone number, without normalization. Optional. |
| `phone_ext` | string or null | Source extension, kept separate from the number. Optional. |
| `role` | [Reply_TrialContactRole](#reply_trialcontactrole) or null | Source contact role, absent if the registry omitted it. Optional. |
| `unlisted_role` | string or null | Contact role outside the listed roles, kept as the registry wrote it while role stays<br />empty. Optional. |

### Reply_TrialContactRecord

Distinct registry-wide contact collections; site contacts stay on locations.

One of these forms:

- `record` is `"central"`: A central contact for this trial. Fields: `data` ([Reply_TrialContact](#reply_trialcontact)).
- `record` is `"official"`: An overall official for this trial. Fields: `data` ([Reply_TrialOfficial](#reply_trialofficial)).

### Reply_TrialContactRole

Role assigned to the named contact, such as study chair or investigator.

Values: `CONTACT`, `STUDY_CHAIR`, `STUDY_DIRECTOR`, `PRINCIPAL_INVESTIGATOR`, `SUB_INVESTIGATOR`.

### Reply_TrialEligibilityAgeScope

The registry age bounds apply to the study as a whole.

Values: `study-wide`.

### Reply_TrialEligibilityArm

This page's criteria under one registry arm heading.

| Field | Type | Meaning |
| --- | --- | --- |
| `exclusion` | list of string or null | The arm's exclusion items on this page, in source order. Optional. |
| `heading` | string | Registry arm title, repeated on continuation pages for this arm. |
| `inclusion` | list of string or null | The arm's inclusion items on this page, in source order. Optional. |
| `preamble` | string or null | This arm's text outside an identifiable criteria list. Optional. |

### Reply_TrialEligibilityPage

Character paging preserves source whitespace and counts Unicode scalar values.

| Field | Type | Meaning |
| --- | --- | --- |
| `age_scope` | [Reply_TrialEligibilityAgeScope](#reply_trialeligibilityagescope) or null | Scope of the registry age fields. Optional. |
| `arms` | list of [Reply_TrialEligibilityArm](#reply_trialeligibilityarm) | Named eligibility arms on this page, in source order. Optional. |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | Checked request for the next intact fragment, absent when complete. Optional. |
| `criteria` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | Original criteria text without heading interpretation. Optional. |
| `criterion_continues` | boolean | The page ends within a criterion whose lines exceed the page budget. Optional. |
| `exclusion` | list of string or null | Split text only: this page's registry lines below "Exclusion Criteria" headings, each with its<br />nested lines, word for word in source order. Absent when this page holds no exclusion heading<br />or item; other pages may hold them. Optional. |
| `healthy_volunteers` | boolean or null | Registry healthy volunteer flag. Optional. |
| `inclusion` | list of string or null | Split text only: this page's registry lines below "Inclusion Criteria" headings, each with its<br />nested lines, word for word in source order. Absent when this page holds no inclusion heading<br />or item; other pages may hold them. Optional. |
| `maximum_age` | [Reply_TrialAgeBound](/reference/schemas/types/#reply_trialagebound) or null | Registry maximum age. Optional. |
| `minimum_age` | [Reply_TrialAgeBound](/reference/schemas/types/#reply_trialagebound) or null | Registry minimum age. Optional. |
| `not_split` | string or null | Why the text is not split: it lacks one of the two headings or has another line ending in "criteria:", so `criteria` holds it whole. Optional. |
| `offset` | integer (uint32) | Original character offset. |
| `preamble` | string or null | Split text only: this page's registry text before its first "Inclusion Criteria" or "Exclusion Criteria" heading. Optional. |
| `sex` | [Reply_TrialSex](/reference/schemas/types/#reply_trialsex) or null | Registry sex restriction. Optional. |
| `total_characters` | integer (uint32) | Complete original text length in Unicode scalar values. |
| `unlisted_sex` | string or null | Registry sex restriction outside ALL, FEMALE and MALE, kept as published while sex<br />stays empty. Optional. |

### Reply_TrialEnrollment

Registered enrollment with the registry's own actual or estimated qualifier; never a derived number.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint64) | Participants enrolled, or expected to enroll when estimated, as registered. |
| `kind` | [Reply_TrialDateKind](/reference/schemas/types/#reply_trialdatekind) or null | The registry's actual or estimated qualifier, the same pair it uses for dates. Optional. |
| `unlisted_kind` | string or null | Registry qualifier that is neither actual nor estimated, kept as published while kind<br />stays empty. Optional. |

### Reply_TrialEvent

One adverse-event term with its statistics by group.

| Field | Type | Meaning |
| --- | --- | --- |
| `assessmentType` | string or null | Whether the events were collected systematically or not. Optional. |
| `notes` | string or null | Registry note on the term. Optional. |
| `organSystem` | string or null | Organ system the registry files the term under. Optional. |
| `sourceVocabulary` | string or null | Vocabulary the term comes from, such as a MedDRA version. Optional. |
| `stats` | list of [Reply_TrialEventStats](#reply_trialeventstats) | Statistics for each group. Optional. |
| `term` | string or null | Adverse-event term, as written. Optional. |

### Reply_TrialEventGroup

One adverse-event group with the counts the registry reports for it; no rates are derived.

| Field | Type | Meaning |
| --- | --- | --- |
| `deathsNumAffected` | integer or null | Participants in the group who died, as reported. Optional. |
| `deathsNumAtRisk` | integer or null | Participants in the group at risk of death, as reported. Optional. |
| `description` | string or null | Registry description of the group. Optional. |
| `id` | string or null | Registry group ID, such as EG000, that event statistics refer to. Optional. |
| `otherNumAffected` | integer or null | Participants in the group with another adverse event, as reported. Optional. |
| `otherNumAtRisk` | integer or null | Participants in the group at risk of another adverse event, as reported. Optional. |
| `seriousNumAffected` | integer or null | Participants in the group with a serious adverse event, as reported. Optional. |
| `seriousNumAtRisk` | integer or null | Participants in the group at risk of a serious adverse event, as reported. Optional. |
| `title` | string or null | Title of the group. Optional. |

### Reply_TrialEventStats

One group's counts for an adverse-event term, as reported.

| Field | Type | Meaning |
| --- | --- | --- |
| `groupId` | string or null | Registry group ID the counts belong to. Optional. |
| `numAffected` | integer or null | Participants in the group with the event. Optional. |
| `numAtRisk` | integer or null | Participants in the group at risk of the event. Optional. |
| `numEvents` | integer or null | Number of events in the group. Optional. |

### Reply_TrialFlowAchievement

Participants reaching a milestone in one flow group, as reported.

| Field | Type | Meaning |
| --- | --- | --- |
| `comment` | string or null | Registry note on the count. Optional. |
| `groupId` | string or null | Registry group ID the count belongs to. Optional. |
| `numSubjects` | string or null | Participants reaching the milestone, as written. Optional. |
| `numUnits` | string or null | Units reaching the milestone when units are not participants, as written. Optional. |

### Reply_TrialFlowDrop

One reason participants did not complete a flow period.

| Field | Type | Meaning |
| --- | --- | --- |
| `comment` | string or null | Registry note on the reason. Optional. |
| `reasons` | list of [Reply_TrialFlowReason](#reply_trialflowreason) | Participants leaving for this reason in each group. Optional. |
| `type` | string or null | Reason, such as Withdrawal by Subject, as written. Optional. |

### Reply_TrialFlowMilestone

One milestone of a flow period, such as STARTED, COMPLETED or NOT COMPLETED.

| Field | Type | Meaning |
| --- | --- | --- |
| `achievements` | list of [Reply_TrialFlowAchievement](#reply_trialflowachievement) | Participants reaching the milestone in each group. Optional. |
| `comment` | string or null | Registry note on the milestone. Optional. |
| `type` | string or null | Milestone name, as written. Optional. |

### Reply_TrialFlowPeriod

One participant-flow period; counts are never summed or subtracted.

| Field | Type | Meaning |
| --- | --- | --- |
| `dropWithdraws` | list of [Reply_TrialFlowDrop](#reply_trialflowdrop) | Reasons participants did not complete the period. Optional. |
| `milestones` | list of [Reply_TrialFlowMilestone](#reply_trialflowmilestone) | Milestones of the period, such as started and completed. Optional. |
| `title` | string or null | Title of the period, such as Overall Study. Optional. |

### Reply_TrialFlowReason

Participants leaving for one reason in one flow group, as reported.

| Field | Type | Meaning |
| --- | --- | --- |
| `comment` | string or null | Registry note on the count. Optional. |
| `groupId` | string or null | Registry group ID the count belongs to. Optional. |
| `numSubjects` | string or null | Participants leaving for the reason, as written. Optional. |

### Reply_TrialIntervention

Registry intervention, retaining aliases and arm labels.

| Field | Type | Meaning |
| --- | --- | --- |
| `arm_group_labels` | list of string | Source arm relationships. Optional. |
| `description` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | Registry explanation of what the intervention involves. Optional. |
| `kind` | [Reply_TrialInterventionKind](#reply_trialinterventionkind) or null | Registry category of the intervention, such as drug or procedure. Optional. |
| `name` | string or null | Intervention name exactly as listed by the registry. Optional. |
| `other_names` | list of string | Source aliases, without invented expansion. Optional. |
| `unlisted_kind` | string or null | Registry intervention category outside the published list, kept as published while kind<br />stays empty. Optional. |

### Reply_TrialInterventionKind

Category assigned to a treatment or procedure by the trial registry.

Type: string.

### Reply_TrialItemFailure

Why one trial in a batch was not read.

| Field | Type | Meaning |
| --- | --- | --- |
| `problem` | string | What went wrong and what to do, in plain words. |
| `reason` | [Reply_Reason](/reference/schemas/types/#reply_reason) or null | Typed reason; absent for a local storage error. Optional. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | The source that was asked. |

### Reply_TrialLocation

One source site, kept whole during pagination.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | string or null | City in which the study site is located. Optional. |
| `contacts` | list of [Reply_TrialContact](#reply_trialcontact) | Contacts belong only to this site, in source order. Optional. |
| `coordinates` | [Reply_TrialCoordinates](/reference/schemas/types/#reply_trialcoordinates) or null | Registry coordinates without a derived distance. Optional. |
| `country` | string or null | Country in which the study site is located. Optional. |
| `distance_mi` | number or null | Straight-line miles from the requested --lat/--lon point, not travel distance; absent without a point or site coordinates. Optional. |
| `facility` | string or null | Source facility name, absent only when not supplied. Optional. |
| `state` | string or null | Source state or region. Optional. |
| `status` | [Reply_TrialSiteStatus](/reference/schemas/types/#reply_trialsitestatus) or null | Recruitment status reported for the individual site. Optional. |
| `unlisted_status` | string or null | Site status outside the listed statuses, kept as the registry wrote it while status<br />stays empty. Optional. |
| `zip` | string or null | Source postal code. Optional. |

### Reply_TrialOfficial

An overall official, distinct from a central or site contact.

| Field | Type | Meaning |
| --- | --- | --- |
| `affiliation` | string or null | Source organization. Optional. |
| `name` | string or null | Registered name. Optional. |
| `role` | [Reply_TrialOfficialRole](#reply_trialofficialrole) or null | Source official role. Optional. |
| `unlisted_role` | string or null | Official role outside the listed roles, kept as the registry wrote it while role stays<br />empty. Optional. |

### Reply_TrialOfficialRole

Role held by an official responsible for the study as a whole.

Values: `SUB_INVESTIGATOR`, `PRINCIPAL_INVESTIGATOR`, `STUDY_DIRECTOR`, `STUDY_CHAIR`.

### Reply_TrialOutcome

One whole registered outcome with its attached time frame.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | Registry explanation of how the outcome is defined or measured. Optional. |
| `kind` | [Reply_TrialOutcomeKind](/reference/schemas/types/#reply_trialoutcomekind) | Source collection. |
| `measure` | string or null | Name of the outcome or endpoint measured in the trial. Optional. |
| `time_frame` | string or null | When the outcome is assessed, in the registry's original wording. Optional. |

### Reply_TrialParticipantFlow

Participant-flow notes; the flow's groups and periods are records of their own.

| Field | Type | Meaning |
| --- | --- | --- |
| `preAssignmentDetails` | string or null | What happened between enrollment and assignment to a group, in the registry's words. Optional. |
| `recruitmentDetails` | string or null | Where and when participants were recruited, in the registry's words. Optional. |
| `typeUnitsAnalyzed` | string or null | Units counted when they are not participants, such as eyes or lesions. Optional. |

### Reply_TrialPostedCard

The registry protocol card, with its enrollment, stop reason and results date.

| Field | Type | Meaning |
| --- | --- | --- |
| `acronym` | string or null | Short name or acronym the registry lists for the study. Optional. |
| `brief_summary` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | Whole brief summary, preserving whitespace. Optional. |
| `completion` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source completion date, when present. Optional. |
| `conditions` | list of string | All registered condition names. Optional. |
| `enrollment` | [Reply_TrialEnrollment](#reply_trialenrollment) or null | Registered enrollment, absent when the record carries no usable count. Optional. |
| `has_results` | boolean or null | Whether the registry says results have been posted, absent when the record carries<br />no flag. Optional. |
| `id` | [Reply_SourceIdentifier_Text](/reference/schemas/types/#reply_sourceidentifier_text) | Primary identifier in the publisher's registry. |
| `interventions` | list of string | All registered intervention names. Optional. |
| `more_ids` | boolean or null | Secondary IDs are on the full card. Run `biomcp get trial &lt;NCT ID&gt;` with no section<br />arguments, using the canonical NCT ID from this card's `id.id`. Optional. |
| `official_title` | string or null | Official protocol title the registry lists. Optional. |
| `phases` | list of string | Exact phase spellings reported by the registry. Optional. |
| `primary_completion` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source primary completion date, when present. Optional. |
| `primary_purpose` | string or null | Primary purpose of the study as the registry spells it, such as TREATMENT. Optional. |
| `results_first_posted` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date results were first posted publicly, distinct from submission and update dates. Optional. |
| `secondary_ids` | list of [Reply_TrialIdentifier](/reference/schemas/types/#reply_trialidentifier) or null | Additional identifiers in source order. An empty list records that the source<br />gave none. An absent field means the identifiers were omitted or unavailable. Optional. |
| `sponsor` | string or null | Lead sponsor as registered. Optional. |
| `start` | [Reply_TrialDate](/reference/schemas/types/#reply_trialdate) or null | Source start date, when present. Optional. |
| `status` | string or null | Exact overall status spelling reported by the registry. Optional. |
| `study_type` | string or null | Exact study type spelling reported by the registry. Optional. |
| `title` | string or null | Source brief title, absent when missing or rejected. Optional. |
| `updated` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Last posted registry update, absent when missing or rejected. Optional. |
| `updated_kind` | [Reply_TrialDateKind](/reference/schemas/types/#reply_trialdatekind) or null | Qualifier attached to the posted update date when the registry supplies one. Optional. |
| `updated_unlisted_kind` | string or null | Update-date qualifier that is neither actual nor estimated, kept as published while<br />updated_kind stays empty. Optional. |
| `url` | string or null | Canonical publisher record URL, when available. Optional. |
| `why_stopped` | string or null | The registry's own reason the study stopped early, absent when it gives none. Optional. |

### Reply_TrialPostedOutcome

One posted outcome measure with its groups, denominators, values and analyses.

| Field | Type | Meaning |
| --- | --- | --- |
| `analyses` | list of [Reply_TrialResultAnalysis](#reply_trialresultanalysis) | Statistical analyses posted for this measure. Optional. |
| `calculatePct` | boolean or null | Whether the registry asks for percentages to be shown beside counts. Optional. |
| `classes` | list of [Reply_TrialResultClass](#reply_trialresultclass) | Rows of reported values, each with its own categories. Optional. |
| `denomUnits` | string or null | Unit of the denominators, such as participants. Optional. |
| `denoms` | list of [Reply_TrialResultDenominator](#reply_trialresultdenominator) | Number analyzed in each group, by unit. Optional. |
| `description` | string or null | Registry description of what the measure is and how it was assessed. Optional. |
| `dispersionType` | string or null | Kind of spread reported with the values, such as a standard deviation or a confidence<br />interval. Optional. |
| `groups` | list of [Reply_TrialResultGroup](#reply_trialresultgroup) | Groups compared in this measure. Optional. |
| `paramType` | string or null | Kind of value reported, such as a count, a mean or a median. Optional. |
| `populationDescription` | string or null | Who was analyzed for this measure, in the registry's words. Optional. |
| `reportingStatus` | string or null | Whether data for the measure were posted or not posted. Optional. |
| `timeFrame` | string or null | When the measure was assessed, in the registry's words. Optional. |
| `title` | string or null | Title of the outcome measure. Optional. |
| `type` | string or null | Registry collection of the measure, such as PRIMARY or SECONDARY. Optional. |
| `typeUnits` | string or null | Units analyzed when they are not participants, such as eyes or lesions. Optional. |
| `unitOfMeasure` | string or null | Unit of the reported values. Optional. |

### Reply_TrialRecords_TrialArmRecord

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialArmRecord](#reply_trialarmrecord) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialContactRecord

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialContactRecord](#reply_trialcontactrecord) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialDocument

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialDocument](/reference/schemas/types/#reply_trialdocument) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialLocation

A page of sites after location filters.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialLocation](#reply_triallocation) | Whole records, in the source's order. Optional. |
| `missing_coordinates` | integer (uint32) | Count of sites without coordinates after state and status filters, before radius and paging. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialOutcome

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialOutcome](#reply_trialoutcome) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialReference

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialReference](#reply_trialreference) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialRecords_TrialResultRecord

One page of whole records, in the source's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialResultRecord](#reply_trialresultrecord) | Whole records, in the source's order. Optional. |
| `offset` | integer (uint32) | How many of the source's records come before this page. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `total` | integer (uint32) | How many records the source's list holds. |

### Reply_TrialReference

An unchanged registry reference in source order.

| Field | Type | Meaning |
| --- | --- | --- |
| `citation` | string or null | Complete bibliographic citation as supplied by the registry. Optional. |
| `kind` | [Reply_TrialReferenceKind](#reply_trialreferencekind) or null | Registry category for why the citation is attached to the study. Optional. |
| `pmid` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) or null | Registry-supplied PubMed identity, when present. Optional. |
| `unlisted_kind` | string or null | Reference category outside the listed kinds, kept as the registry wrote it while kind<br />stays empty. Optional. |

### Reply_TrialReferenceKind

ClinicalTrials.gov's classification of a study citation, such as background or results.

Values: `BACKGROUND`, `RESULT`, `DERIVED`.

### Reply_TrialRemainingOutcome

One posted outcome measure left off a trial results page.

| Field | Type | Meaning |
| --- | --- | --- |
| `time_frame` | string or null | When the measure was assessed, in the registry's words. Optional. |
| `title` | string or null | Title of the outcome measure. Optional. |
| `type` | string or null | Registry outcome type as reported, such as PRIMARY or SECONDARY. Optional. |

### Reply_TrialRemainingOutcomes

Bounded list of posted outcome titles left off a trial results page.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_TrialRemainingOutcome](#reply_trialremainingoutcome) | Remaining outcome titles with type and time frame, primary first, capped. Optional. |
| `not_listed` | integer (uint32) | Remaining outcomes left off this list by the cap; `items.len() + not_listed == total`. |
| `total` | integer (uint32) | Total posted outcomes after this page not shown in `items`. |

### Reply_TrialResultAnalysis

One posted statistical analysis and the groups it compares, as reported.

| Field | Type | Meaning |
| --- | --- | --- |
| `ciLowerLimit` | string or null | Reported lower limit of the confidence interval, as written. Optional. |
| `ciLowerLimitComment` | string or null | Registry note on the lower limit, such as why it was not estimable. Optional. |
| `ciNumSides` | string or null | Whether the interval is one-sided or two-sided. Optional. |
| `ciPctValue` | string or null | Confidence level of the interval, in percent, as written. Optional. |
| `ciUpperLimit` | string or null | Reported upper limit of the confidence interval, as written. Optional. |
| `ciUpperLimitComment` | string or null | Registry note on the upper limit, such as why it was not estimable. Optional. |
| `dispersionType` | string or null | Kind of spread reported with the estimate. Optional. |
| `dispersionValue` | string or null | Reported spread of the estimate, as written. Optional. |
| `estimateComment` | string or null | Registry note on the estimate. Optional. |
| `groupDescription` | string or null | Registry description of the comparison groups. Optional. |
| `groupIds` | list of string | Registry group IDs the analysis compares. Optional. |
| `nonInferiorityComment` | string or null | Registry note on the non-inferiority or equivalence margin. Optional. |
| `nonInferiorityType` | string or null | Kind of hypothesis, such as superiority or non-inferiority. Optional. |
| `otherAnalysisDescription` | string or null | Registry description of an analysis that fits none of the structured fields. Optional. |
| `pValue` | string or null | Reported p-value, as written. Optional. |
| `pValueComment` | string or null | Registry note on the p-value, such as an adjustment. Optional. |
| `paramType` | string or null | Kind of estimate, such as a hazard ratio or an odds ratio. Optional. |
| `paramValue` | string or null | Reported estimate, as written. Optional. |
| `statisticalComment` | string or null | Registry note on the statistical method. Optional. |
| `statisticalMethod` | string or null | Statistical test or method, as written. Optional. |

### Reply_TrialResultCategory

One category of a row, such as a response level, with its values by group.

| Field | Type | Meaning |
| --- | --- | --- |
| `measurements` | list of [Reply_TrialResultMeasurement](#reply_trialresultmeasurement) | Values reported for each group. Optional. |
| `title` | string or null | Title of the category, absent when the row has a single category. Optional. |

### Reply_TrialResultClass

One row of reported values, such as a subgroup or a time point; never regrouped.

| Field | Type | Meaning |
| --- | --- | --- |
| `categories` | list of [Reply_TrialResultCategory](#reply_trialresultcategory) | Categories of the row, each holding its values by group. Optional. |
| `denoms` | list of [Reply_TrialResultDenominator](#reply_trialresultdenominator) | Number analyzed in each group for this row, when it differs from the measure's. Optional. |
| `title` | string or null | Title of the row, absent when the measure has a single row. Optional. |

### Reply_TrialResultCount

One group's reported count, kept as the registry's string.

| Field | Type | Meaning |
| --- | --- | --- |
| `groupId` | string or null | Registry group ID the count belongs to. Optional. |
| `value` | string or null | Reported count, as written. Optional. |

### Reply_TrialResultDenominator

Number analyzed in each group for one unit, as reported.

| Field | Type | Meaning |
| --- | --- | --- |
| `counts` | list of [Reply_TrialResultCount](#reply_trialresultcount) | Count for each group. Optional. |
| `units` | string or null | Unit that was counted, such as participants. Optional. |

### Reply_TrialResultGroup

One arm or comparison group of the posted results, named by its group ID.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | string or null | Registry description of the group. Optional. |
| `id` | string or null | Registry group ID, such as OG000, that values and counts refer to. Optional. |
| `title` | string or null | Title of the group. Optional. |

### Reply_TrialResultMeasurement

One group's reported value with its spread or limits; the strings are never recomputed.

| Field | Type | Meaning |
| --- | --- | --- |
| `comment` | string or null | Registry note on the value, such as why it was not estimable. Optional. |
| `groupId` | string or null | Registry group ID the value belongs to. Optional. |
| `lowerLimit` | string or null | Reported lower limit of a range or interval, as written. Optional. |
| `spread` | string or null | Reported spread, such as a standard deviation, as written. Optional. |
| `upperLimit` | string or null | Reported upper limit of a range or interval, as written. Optional. |
| `value` | string or null | Reported value, as written. Optional. |

### Reply_TrialResultRecord

One whole record of a trial's posted results: outcomes first, then participant flow, baseline, and adverse-event scope, groups, serious and other terms.

One of these forms:

- `record` is `"outcome"`: Posted outcome measure, including group denominators, values and analyses. Fields: `data` ([Reply_TrialPostedOutcome](#reply_trialpostedoutcome)).
- `record` is `"participant-flow"`: Recruitment and pre-assignment notes for the participant flow. Fields: `data` ([Reply_TrialParticipantFlow](#reply_trialparticipantflow)).
- `record` is `"flow-group"`: One participant-flow arm, named by the group IDs in the flow periods. Fields: `data` ([Reply_TrialResultGroup](#reply_trialresultgroup)).
- `record` is `"flow-period"`: One flow period: started, completed and not completed by arm, with reasons. Fields: `data` ([Reply_TrialFlowPeriod](#reply_trialflowperiod)).
- `record` is `"baseline"`: Baseline analysis population and its participant counts by group. Fields: `data` ([Reply_TrialBaseline](#reply_trialbaseline)).
- `record` is `"baseline-group"`: One baseline group, named by the group IDs in the baseline measures. Fields: `data` ([Reply_TrialResultGroup](#reply_trialresultgroup)).
- `record` is `"baseline-measure"`: One baseline characteristic with its values by group. Fields: `data` ([Reply_TrialBaselineMeasure](#reply_trialbaselinemeasure)).
- `record` is `"adverse-events"`: Adverse-event collection scope. Fields: `data` ([Reply_TrialAdverseEvents](#reply_trialadverseevents)).
- `record` is `"adverse-event-group"`: One adverse-event group with its reported counts. Fields: `data` ([Reply_TrialEventGroup](#reply_trialeventgroup)).
- `record` is `"serious-event"`: One serious adverse-event term with its group statistics. Fields: `data` ([Reply_TrialEvent](#reply_trialevent)).
- `record` is `"other-event"`: One other (not serious) adverse-event term with its group statistics. Fields: `data` ([Reply_TrialEvent](#reply_trialevent)).

### Reply_TrialResultsPage

One page of posted trial results, with a bounded list of outcomes left off this page.

| Field | Type | Meaning |
| --- | --- | --- |
| `continuation` | [Reply_TrialGet](/reference/schemas/types/#reply_trialget) or null | The request that reads the next records. Missing when there are no more. Optional. |
| `items` | list of [Reply_TrialResultRecord](#reply_trialresultrecord) | Complete records on this page, primary outcomes before secondary ones. Optional. |
| `offset` | integer (uint32) | Offset in the ordered results collection. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) | The page every list states: offset, rows returned and total (1061). |
| `remaining_outcomes` | [Reply_TrialRemainingOutcomes](#reply_trialremainingoutcomes) or null | Posted outcomes after this page that did not fit here, primary first; absent when none remain. Optional. |
| `total` | integer (uint32) | Ordered collection size. |

### Reply_TrialSections

Independently bounded sections from the same source protocol snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `arms` | [Reply_Section_TrialRecords_TrialArmRecord](#reply_section_trialrecords_trialarmrecord) or null | Whole source arm and intervention records. Optional. |
| `baseline` | [Reply_Section_TrialRecords_TrialResultRecord](#reply_section_trialrecords_trialresultrecord) or null | Baseline-characteristics records from the posted results alone, in source order. Optional. |
| `contacts` | [Reply_Section_TrialRecords_TrialContactRecord](#reply_section_trialrecords_trialcontactrecord) or null | Central contacts followed by overall officials, each in source order. Optional. |
| `documents` | [Reply_Section_TrialRecords_TrialDocument](#reply_section_trialrecords_trialdocument) or null | Posted document manifest, without downloading its files. Optional. |
| `eligibility` | [Reply_Section_TrialEligibilityPage](#reply_section_trialeligibilitypage) or null | Source eligibility fields and exact text fragment. Optional. |
| `flow` | [Reply_Section_TrialRecords_TrialResultRecord](#reply_section_trialrecords_trialresultrecord) or null | Participant-flow records from the posted results alone, in source order. Optional. |
| `locations` | [Reply_Section_TrialRecords_TrialLocation](#reply_section_trialrecords_triallocation) or null | Whole sites with their original contacts attached. Optional. |
| `outcomes` | [Reply_Section_TrialRecords_TrialOutcome](#reply_section_trialrecords_trialoutcome) or null | Whole registered outcomes. Optional. |
| `references` | [Reply_Section_TrialRecords_TrialReference](#reply_section_trialrecords_trialreference) or null | Source publication records, without inferred roles. Optional. |
| `results` | [Reply_Section_TrialResultsPage](#reply_section_trialresultspage) or null | Posted outcomes (primary first), then participant flow, baseline and adverse events. Optional. |

</details>

## Next

[`biomcp get trial`](/reference/commands/get-trial/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
