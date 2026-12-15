---
title: Reply of biomcp get drug (biomcp.drug-sections/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-sections/6."
goal: "Parse the biomcp.drug-sections/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-sections/6
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-sections/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-sections/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugSections](#reply_drugsections). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugSections

Several sections of one drug or a current-label batch, one part per requested heading.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The first identity read, with its name lookup when requested; absent when no part found a record. Optional. |
| `parts` | list of [Reply_DrugSectionPart](#reply_drugsectionpart) | Parts in the caller's order. |

### Other types in this reply

19 more types appear only in this reply: [Reply_DrugApprovalsPart](#reply_drugapprovalspart), [Reply_DrugCivicPart](#reply_drugcivicpart), [Reply_DrugIndicationsPart](#reply_drugindicationspart), [Reply_DrugInteractionsPart](#reply_druginteractionspart), [Reply_DrugLabelHistoryPart](#reply_druglabelhistorypart), [Reply_DrugLabelPart](#reply_druglabelpart), [Reply_DrugRegulatoryPart](#reply_drugregulatorypart), [Reply_DrugSectionPart](#reply_drugsectionpart), [Reply_DrugSectionReply_DrugApprovalsPart](#reply_drugsectionreply_drugapprovalspart), [Reply_DrugSectionReply_DrugCivicPart](#reply_drugsectionreply_drugcivicpart), [Reply_DrugSectionReply_DrugIndicationsPart](#reply_drugsectionreply_drugindicationspart), [Reply_DrugSectionReply_DrugInteractionsPart](#reply_drugsectionreply_druginteractionspart), [Reply_DrugSectionReply_DrugLabelHistoryPart](#reply_drugsectionreply_druglabelhistorypart), [Reply_DrugSectionReply_DrugLabelPart](#reply_drugsectionreply_druglabelpart), [Reply_DrugSectionReply_DrugRegulatoryPart](#reply_drugsectionreply_drugregulatorypart), [Reply_DrugSectionReply_DrugTargetsPart](#reply_drugsectionreply_drugtargetspart), [Reply_DrugSectionReply_DrugXrefsPart](#reply_drugsectionreply_drugxrefspart), [Reply_DrugTargetsPart](#reply_drugtargetspart), [Reply_DrugXrefsPart](#reply_drugxrefspart). Open the list below to read their fields.

<details>
<summary>Fields of the 19 other types</summary>

### Reply_DrugApprovalsPart

Approvals without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `approvals` | [Reply_Section_DrugRecords_DrugFdaSubmission](/reference/schemas/types/#reply_section_drugrecords_drugfdasubmission) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `order` | string | Presentation order of application submissions, without interpreting their statuses. |
| `products` | list of [Reply_DrugFdaProduct](/reference/schemas/types/#reply_drugfdaproduct) | [Native](/concepts/glossary/#native) products, filtered only by an explicit product number; independent of submissions. Optional. |
| `source_updated` | [Reply_SourceUpdated](/reference/schemas/types/#reply_sourceupdated) or null | Native FDA dataset last_updated date, independent of submission dates and retrieval. Optional. |

### Reply_DrugCivicPart

CIViC context without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `civic` | [Reply_Section_DrugCivicStreams](/reference/schemas/types/#reply_section_drugcivicstreams) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |

### Reply_DrugIndicationsPart

Indication facts for the reply's drug identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `indication_attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) or null | Attribution shared by Open Targets indications. ChEMBL identifies each claim separately. Optional. |
| `indications` | [Reply_Section_DrugRecords_DrugIndicationRow](/reference/schemas/types/#reply_section_drugrecords_drugindicationrow) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `regulatory_context` | string or null | The command for FDA application events matched independently by drug name. Optional. |

### Reply_DrugInteractionsPart

Interactions without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What DDInter's files hold: a level per listed pair and no management text; and, for a<br />partner, whether DDInter names that drug at all. Optional. |
| `interactions` | [Reply_Section_DrugRecords_DrugInteractionClaim](/reference/schemas/types/#reply_section_drugrecords_druginteractionclaim) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `levels` | list of [Reply_DrugLevelCount](/reference/schemas/types/#reply_druglevelcount) | Pairs per DDInter level across every listed pair, not only this page; most severe first. Optional. |
| `partners` | list of [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | DDInter identities the requested partner names; empty when DDInter's files name no such drug. Optional. |

### Reply_DrugLabelHistoryPart

Label history without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `answer` | [Reply_Text](/reference/schemas/types/#reply_text) | What the versions read establish about when the text appeared. |
| `before` | [Reply_LabelVersion](/reference/schemas/types/#reply_labelversion) or null | The latest version before `first` whose section was read and holds no searched text. Optional. |
| `first` | [Reply_LabelVersionMatch](/reference/schemas/types/#reply_labelversionmatch) or null | The earliest confirmed match read, if the reply can establish one. Optional. |
| `method` | [Reply_Text](/reference/schemas/types/#reply_text) | How versions were chosen, and the assumption the answer rests on when it rests on one. |
| `not_opened` | integer (uint32) | Versions this call never opened. An unopened version leaves the answer open if it<br />precedes the earliest match or if no match was found. Optional. |
| `on_or_before` | boolean | True when any version older than `first` was unreadable or unopened.<br />The first appearance could be earlier than `first`. Optional. |
| `read` | list of [Reply_LabelVersion](/reference/schemas/types/#reply_labelversion) | Every version opened, oldest first, with what reading it found. |
| `section` | [Reply_LabelHistorySection](/reference/schemas/types/#reply_labelhistorysection) | The section searched. |
| `stopped` | boolean | True when the call stopped at its read bound or time limit before the search finished;<br />the reply's next step continues with `--every-version` and `--section-offset`. Optional. |
| `versions` | integer (uint32) | Label versions Drugs@FDA lists for the application: one per distinct label PDF. |

### Reply_DrugLabelPart

One label heading without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | How to read one of those sections, which requested section the label lacks, or why a section returned no text in this reply. Optional. |
| `label` | [Reply_Section_DrugLabelText](/reference/schemas/types/#reply_section_druglabeltext) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |
| `label_section` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested label heading, as given. Optional. |
| `recent_major_changes` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Lines of the label's Recent Major Changes section, as published, in label order. Optional. |
| `sections` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Section headings from the label, as published, in label order; a search of the label may keep only the sections that matched. Optional. |

### Reply_DrugRegulatoryPart

Regulator events without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `date_roles` | list of [Reply_AuthorizationDateRole](/reference/schemas/types/#reply_authorizationdaterole) | The publisher's description of each date role. Optional. |
| `regulatory` | [Reply_Section_DrugRecords_AuthorizationEvent](/reference/schemas/types/#reply_section_drugrecords_authorizationevent) or null | EMA medicine events. Each indication is the publisher's web summary. Optional. |
| `regulatory_context` | [Reply_Section_DrugRegulatoryContext](/reference/schemas/types/#reply_section_drugregulatorycontext) or null | FDA lookup state and application facts for an Open Targets drug name. Optional. |

### Reply_DrugSectionPart

One requested section, named by `section`, and what a call for it alone answers in `reply`, less the drug identity the reply states once.

One of these forms:

- `section` is `"xrefs"`: Cross-references. Fields: `reply` ([Reply_DrugSectionReply_DrugXrefsPart](#reply_drugsectionreply_drugxrefspart)).
- `section` is `"targets"`: Targets. Fields: `reply` ([Reply_DrugSectionReply_DrugTargetsPart](#reply_drugsectionreply_drugtargetspart)).
- `section` is `"indications"`: Indications. Fields: `reply` ([Reply_DrugSectionReply_DrugIndicationsPart](#reply_drugsectionreply_drugindicationspart)).
- `section` is `"civic"`: CIViC context. Fields: `reply` ([Reply_DrugSectionReply_DrugCivicPart](#reply_drugsectionreply_drugcivicpart)).
- `section` is `"label"`: One label heading. Fields: `reply` ([Reply_DrugSectionReply_DrugLabelPart](#reply_drugsectionreply_druglabelpart)).
- `section` is `"approvals"`: Approvals. Fields: `reply` ([Reply_DrugSectionReply_DrugApprovalsPart](#reply_drugsectionreply_drugapprovalspart)).
- `section` is `"label-history"`: Label history. Fields: `reply` ([Reply_DrugSectionReply_DrugLabelHistoryPart](#reply_drugsectionreply_druglabelhistorypart)).
- `section` is `"regulatory"`: Regulator events. Fields: `reply` ([Reply_DrugSectionReply_DrugRegulatoryPart](#reply_drugsectionreply_drugregulatorypart)).
- `section` is `"interactions"`: Interactions. Fields: `reply` ([Reply_DrugSectionReply_DrugInteractionsPart](#reply_drugsectionreply_druginteractionspart)).

### Reply_DrugSectionReply_DrugApprovalsPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugApprovalsPart](#reply_drugapprovalspart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugCivicPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugCivicPart](#reply_drugcivicpart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugIndicationsPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugIndicationsPart](#reply_drugindicationspart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugInteractionsPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugInteractionsPart](#reply_druginteractionspart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugLabelHistoryPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugLabelHistoryPart](#reply_druglabelhistorypart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugLabelPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugLabelPart](#reply_druglabelpart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugRegulatoryPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugRegulatoryPart](#reply_drugregulatorypart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugTargetsPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugTargetsPart](#reply_drugtargetspart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugSectionReply_DrugXrefsPart

One part's own outcome, paging and next calls.

| Field | Type | Meaning |
| --- | --- | --- |
| `identity` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) or null | The drug this part describes, only when it differs from the reply's identity. Optional. |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The requested SPL set ID for this part of a label batch, even when unread. Optional. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this part. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Section page metadata. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Fields BioMCP could not accept from a source record, each with its reason. Optional. |
| `result` | [Reply_DrugXrefsPart](#reply_drugxrefspart) or null | The data the command found. Missing when there is none to return. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | One entry for each source the command asked, with what happened. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This part's outcome. |

### Reply_DrugTargetsPart

Targets without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `targets` | [Reply_Section_DrugRecords_DrugTargetRelation](/reference/schemas/types/#reply_section_drugrecords_drugtargetrelation) | Existing typed section state, preserving empty, unavailable and skipped outcomes. |

### Reply_DrugXrefsPart

Cross-references without the identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `xrefs` | [Reply_Section_DrugRecords_DrugIdentityRelation](/reference/schemas/types/#reply_section_drugrecords_drugidentityrelation) | Native links with an exact link count, original version and retrieval date. |

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
