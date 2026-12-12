---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-regulatory/4)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-regulatory/4."
goal: "Parse the biomcp.diagnostic-regulatory/4 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-regulatory/4
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-regulatory/4`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-regulatory/4` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticRegulatory](#reply_diagnosticregulatory). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticRegulatory

Exact selected submission regulatory text fragments.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete [native](/concepts/glossary/#native) IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_DiagnosticRegulatoryFragment](#reply_diagnosticregulatoryfragment) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |

### Other types in this reply

4 more types appear only in this reply: [Reply_DeviceSubmissionMetadata](#reply_devicesubmissionmetadata), [Reply_DiagnosticRegulatoryField](#reply_diagnosticregulatoryfield), [Reply_DiagnosticRegulatoryFragment](#reply_diagnosticregulatoryfragment), [Reply_PmaApprovalOrderText](#reply_pmaapprovalordertext). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_DeviceSubmissionMetadata

The dates, review panel, product code and supplement fields of an FDA premarket approval submission.

| Field | Type | Meaning |
| --- | --- | --- |
| `advisory_committee` | string or null | Code for the FDA review panel for the device category. An empty string differs from an absent value. Optional. |
| `advisory_committee_description` | string or null | Full name of the FDA review panel for the device category. An empty string differs from an absent value. Optional. |
| `date_received` | string or null | Date the FDA received the submission, in YYYY-MM-DD in openFDA. An empty string differs from an absent value. Optional. |
| `fed_reg_notice_date` | string or null | Date of the Federal Register notice, in YYYY-MM-DD in openFDA. An empty string differs from an absent value. Optional. |
| `product_code` | string or null | FDA's three-letter code for the device category. An empty string differs from an absent value. Optional. |
| `supplement_reason` | string or null | Reason for the supplement, such as a change in labeling. An empty string differs from an absent value. Optional. |
| `supplement_type` | string or null | Review track or category for the supplement. An empty string differs from an absent value. Optional. |

### Reply_DiagnosticRegulatoryField

Regulatory text available in this source tier.

Values: `ao_statement`.

### Reply_DiagnosticRegulatoryFragment

One bounded regulatory fragment from the exact selected native submission.

| Field | Type | Meaning |
| --- | --- | --- |
| `field` | [Reply_DiagnosticRegulatoryField](#reply_diagnosticregulatoryfield) | Native text field being continued. |
| `metadata` | [Reply_DeviceSubmissionMetadata](#reply_devicesubmissionmetadata) | Native metadata for this exact record, without a duplicated whole statement. |
| `offset` | integer (uint32) | Fragment offset, independent of characters and supplement rows. |
| `submission` | [Reply_DiagnosticPmaHeader](/reference/schemas/types/#reply_diagnosticpmaheader) | Exact selected native record and its dated regulatory metadata. |
| `text` | [Reply_PmaApprovalOrderText](#reply_pmaapprovalordertext) | Complete unmodified text fragment; omitted when the source statement is absent. Optional. |
| `total` | integer (uint32) | Total mechanical fragments. |

### Reply_PmaApprovalOrderText

All or part of the approval order statement in an FDA premarket approval record, unmodified.

Type: string.

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
