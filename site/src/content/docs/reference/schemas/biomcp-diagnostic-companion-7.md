---
title: Reply of biomcp search diagnostic (biomcp.diagnostic-companion/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search diagnostic:
  the fields of schema biomcp.diagnostic-companion/7."
goal: "Parse the biomcp.diagnostic-companion/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-companion/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search diagnostic`](/reference/commands/search-diagnostic/) replies with `schema` set to `biomcp.diagnostic-companion/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-companion/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticCompanion](#reply_diagnosticcompanion). `query` holds [Reply_DiagnosticSearch](/reference/schemas/types/#reply_diagnosticsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticCompanion

Whole distinct physical companion-table rows, each cell's text stated once, with cell-owned identifiers.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete [native](/concepts/glossary/#native) IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_CompanionDiagnosticRow](#reply_companiondiagnosticrow) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `snapshot` | string or null | Immutable local snapshot revision every row of this page was read from, not a publisher row ID. Optional. |

### Other types in this reply

5 more types appear only in this reply: [Reply_CompanionColumn](#reply_companioncolumn), [Reply_CompanionDiagnosticRow](#reply_companiondiagnosticrow), [Reply_CompanionMatch](#reply_companionmatch), [Reply_CompanionRowLinks](#reply_companionrowlinks), [Reply_DiagnosticCellLink](#reply_diagnosticcelllink). Open the list below to read their fields.

<details>
<summary>Fields of the 5 other types</summary>

### Reply_CompanionColumn

A companion row cell that `--name` searches.

Values: `diagnostic`, `drug`.

### Reply_CompanionDiagnosticRow

A physical companion-table row; the two table layouts cannot acquire each other’s cells. Each of FDA's cells is a named field holding its text once; both kinds lead with the row date and the names both tables share.

One of these forms:

- `kind` is `"individual"`: One complete native individual table row. Fields: `biomarker` (string or null, optional), `biomarker_details` (string or null, optional), `biomarker_negated` (boolean, optional), `device` (string or null, optional), `device_ids` (list of [Reply_DiagnosticDeviceId](/reference/schemas/types/#reply_diagnosticdeviceid), optional), `diagnostic` (string or null, optional), `drug` (string or null, optional), `drug_applications` (list of [Reply_FdaDrugApplication](/reference/schemas/types/#reply_fdadrugapplication), optional), `index` (integer (uint32)), `indication` (string or null, optional), `links` ([Reply_CompanionRowLinks](#reply_companionrowlinks), optional), `matched` (list of [Reply_CompanionMatch](#reply_companionmatch), optional), `name_match` (list of [Reply_CompanionColumn](#reply_companioncolumn), optional), `row_date` ([Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null, optional).
- `kind` is `"group"`: One complete native group table row. Fields: `device` (string or null, optional), `device_ids` (list of [Reply_DiagnosticDeviceId](/reference/schemas/types/#reply_diagnosticdeviceid), optional), `diagnostic` (string or null, optional), `drug` (string or null, optional), `drug_applications` (list of [Reply_FdaDrugApplication](/reference/schemas/types/#reply_fdadrugapplication), optional), `index` (integer (uint32)), `indication` (string or null, optional), `links` ([Reply_CompanionRowLinks](#reply_companionrowlinks), optional), `matched` (list of [Reply_CompanionMatch](#reply_companionmatch), optional), `name_match` (list of [Reply_CompanionColumn](#reply_companioncolumn), optional), `row_date` ([Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null, optional).

### Reply_CompanionMatch

How an FDA row matched an application or named regimen partner.

Values: `drug-application`, `regimen-partner`.

### Reply_CompanionRowLinks

The links inside each cell of an FDA companion diagnostic row, under the name of the cell that holds them; a cell without links is empty.

| Field | Type | Meaning |
| --- | --- | --- |
| `biomarker` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the individual table's biomarker cell, in FDA's order. Optional. |
| `biomarker_details` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the individual table's biomarker details cell, in FDA's order. Optional. |
| `device` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the device cell, in FDA's order. Optional. |
| `diagnostic` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the diagnostic cell, in FDA's order. Optional. |
| `drug` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the drug cell, in FDA's order. Optional. |
| `indication` | list of [Reply_DiagnosticCellLink](#reply_diagnosticcelllink) | Links in the indication cell, in FDA's order. Optional. |

### Reply_DiagnosticCellLink

Source link without a name-based identity inference.

| Field | Type | Meaning |
| --- | --- | --- |
| `href` | string (uri-reference) | Original source URL. |
| `label` | string or null | Text displayed for the link in the table cell, when supplied. Optional. |

</details>

## Next

[`biomcp search diagnostic`](/reference/commands/search-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
