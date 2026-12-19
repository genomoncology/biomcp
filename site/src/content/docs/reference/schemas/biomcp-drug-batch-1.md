---
title: Reply of biomcp get drug (biomcp.drug-batch/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-batch/1."
goal: "Parse the biomcp.drug-batch/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-batch/1
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-batch/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-batch/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugBatch](#reply_drugbatch). `query` holds [Reply_DrugBatchGet](#reply_drugbatchget). `query` repeats the request as BioMCP read it.

### Reply_DrugBatch

Multiple drug lookups in caller order within one byte-bounded reply.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DrugBatchItem](#reply_drugbatchitem) | One result per fetched input in caller order. Optional. |

### Reply_DrugBatchGet

Retrieve 2–20 drugs in caller order with bounded reply bytes and pagination.

| Field | Type | Meaning |
| --- | --- | --- |
| `civic_cursor` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Single-drug CIViC cursor; rejected on multi-drug batches. Optional. |
| `civic_kind` | [Reply_CivicClaimKind](/reference/schemas/types/#reply_civicclaimkind) or null | CIViC collection. Evidence or assertions. Only with --source civic. Optional. |
| `civic_profile` | integer or null | Single-drug CIViC molecular profile; rejected on multi-drug batches. Optional. |
| `decision_from` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | From YYYY[-MM[-DD]], inclusive. Approvals or label-history. Optional. |
| `decision_to` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | To YYYY[-MM[-DD]], inclusive. Approvals or label-history. Optional. |
| `document_id` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Single-application FDA letter PDF ID; rejected on multi-drug batches. Optional. |
| `every_version` | boolean | All label-history versions; omit for binary-halving. Optional. |
| `evidence_level` | list of [Reply_CivicEvidenceLevel](/reference/schemas/types/#reply_civicevidencelevel) | A–E<br />[Native](/concepts/glossary/#native) CIViC evidence levels; repeat to include several levels.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `evidence_significance` | [Reply_CivicEvidenceSignificance](/reference/schemas/types/#reply_civicevidencesignificance) or null | Significance<br />Native CIViC evidence significance, such as resistance or sensitivityresponse.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `evidence_status` | [Reply_CivicEvidenceStatus](/reference/schemas/types/#reply_civicevidencestatus) or null | Status<br />Defaults to accepted and submitted. Also filters assertions.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `find` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Exact label text. Repeat for OR. Only with section label or label-history. Optional. |
| `input` | list of [Reply_Text](/reference/schemas/types/#reply_text) | 2–20 published source-native identifiers or complete brand or generic names in caller order. |
| `label_section` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers), comma-separated. Only with section label or label-history. Optional. |
| `partner` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Interaction partner. Only with section interactions. Optional. |
| `product_number` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Single-application product number; rejected on multi-drug batches. Optional. |
| `section` | list of [Reply_DrugSection](/reference/schemas/types/#reply_drugsection) | Named disclosures of the selected source; empty means identity only. Optional. |
| `section_limit` | integer or null | Page size per item's requested section. Optional. |
| `section_offset` | integer or null | Single-item section offset; rejected on multi-drug batches. Optional. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) or null | Source inferred from an unambiguous requested section; otherwise MyChem. Omitted for all-markets reads. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DrugBatchBody](#reply_drugbatchbody), [Reply_DrugBatchItem](#reply_drugbatchitem). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DrugBatchBody

Scalar drug reply payload preserved unchanged inside a batch item, discriminated by `kind`.

One of these forms:

- `kind` is `"card"`: Identity card. Fields: `data` ([Reply_DrugCard](/reference/schemas/types/#reply_drugcard)).
- `kind` is `"recall"`: FDA recall card. Fields: `data` ([Reply_DrugRecall](/reference/schemas/types/#reply_drugrecall)).
- `kind` is `"crl"`: FDA Complete Response Letter card. Fields: `data` ([Reply_DrugCrlCard](/reference/schemas/types/#reply_drugcrlcard)).
- `kind` is `"safety-communication"`: FDA Drug Safety Communication card. Fields: `data` ([Reply_DrugSafetyCommunicationCard](/reference/schemas/types/#reply_drugsafetycommunicationcard)).
- `kind` is `"who"`: WHO prequalification card. Fields: `data` ([Reply_DrugWhoCard](/reference/schemas/types/#reply_drugwhocard)).
- `kind` is `"markets"`: Cross-market authorization comparison. Fields: `data` ([Reply_DrugMarkets](/reference/schemas/types/#reply_drugmarkets)).
- `kind` is `"xrefs"`: Identity cross-references. Fields: `data` ([Reply_DrugXrefs](/reference/schemas/types/#reply_drugxrefs)).
- `kind` is `"targets"`: Target and mechanism relations. Fields: `data` ([Reply_DrugTargets](/reference/schemas/types/#reply_drugtargets)).
- `kind` is `"indications"`: Indication rows. Fields: `data` ([Reply_DrugIndications](/reference/schemas/types/#reply_drugindications)).
- `kind` is `"civic"`: CIViC therapy context. Fields: `data` ([Reply_DrugCivic](/reference/schemas/types/#reply_drugcivic)).
- `kind` is `"label"`: Current FDA label heading. Fields: `data` ([Reply_DrugLabel](/reference/schemas/types/#reply_druglabel)).
- `kind` is `"label-history"`: Historical FDA label PDF search. Fields: `data` ([Reply_DrugLabelHistory](/reference/schemas/types/#reply_druglabelhistory)).
- `kind` is `"approvals"`: Drugs@FDA approval and product history. Fields: `data` ([Reply_DrugApprovals](/reference/schemas/types/#reply_drugapprovals)).
- `kind` is `"regulatory"`: Source-scoped regulator events. Fields: `data` ([Reply_DrugRegulatory](/reference/schemas/types/#reply_drugregulatory)).
- `kind` is `"interactions"`: DDInter drug-drug interactions. Fields: `data` ([Reply_DrugInteractions](/reference/schemas/types/#reply_druginteractions)).
- `kind` is `"essential-medicines"`: WHO eEML listings. Fields: `data` ([Reply_DrugEssentialMedicines](/reference/schemas/types/#reply_drugessentialmedicines)).
- `kind` is `"sections"`: Several sections of one drug. Fields: `data` ([Reply_DrugSections](/reference/schemas/types/#reply_drugsections)).
- `kind` is `"page"`: Disambiguation or candidate page, such as multiple labels under one FDA application. Fields: `data` ([Reply_DrugPage](/reference/schemas/types/#reply_drugpage)).

### Reply_DrugBatchItem

One drug lookup in a batch `get drug` reply, preserving scalar lookup parity.

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) | Original caller drug identifier or name for this item. |
| `local_error` | [Reply_CacheProblem](/reference/schemas/types/#reply_cacheproblem) or null | A problem with BioMCP's local cache: `busy`, `database` or `version`. The sources may still have answered. Optional. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Available next commands for this item. Optional. |
| `page` | [Reply_PageInfo](/reference/schemas/types/#reply_pageinfo) or null | Item-level page metadata when the requested section is itself paged. Optional. |
| `problems` | list of [Reply_Problem](/reference/schemas/types/#reply_problem) | Rejected source fields for this item. Optional. |
| `result` | [Reply_DrugBatchBody](#reply_drugbatchbody) or null | Exact scalar lookup payload, absent when the record was not found or failed. Optional. |
| `sources` | list of [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | Sources actually asked for this item. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | Independent outcome for this drug lookup. |

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
