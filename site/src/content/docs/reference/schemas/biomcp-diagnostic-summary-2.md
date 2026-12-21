---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-summary/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-summary/2."
goal: "Parse the biomcp.diagnostic-summary/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-summary/2
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-summary/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-summary/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticSummary](#reply_diagnosticsummary). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticSummary

FDA-published SSED text for one PMA base application.

| Field | Type | Meaning |
| --- | --- | --- |
| `document` | [Reply_PdfText](/reference/schemas/types/#reply_pdftext) | Mechanical document text with explicit extraction state. |
| `hits` | list of [Reply_PdfTextHit](#reply_pdftexthit) or null | Passages matching a find, in document order; the page counts passages. Optional. |

### Other types in this reply

One more type appear only in this reply: [Reply_PdfTextHit](#reply_pdftexthit). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PdfTextHit

One verbatim passage that contains the found text.

| Field | Type | Meaning |
| --- | --- | --- |
| `fragment` | integer (uint32) | Zero-based text fragment holding the passage start; read it with the fragment offset. |
| `text` | [Reply_DocumentText](/reference/schemas/types/#reply_documenttext) | Verbatim extracted text from shortly before the match through at most 3,072 escaped bytes. |

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
