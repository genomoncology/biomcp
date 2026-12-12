---
title: Reply of biomcp trial document (biomcp.trial-document-text/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp trial document: the
  fields of schema biomcp.trial-document-text/1."
goal: "Parse the biomcp.trial-document-text/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.trial-document-text/1
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp trial document`](/reference/commands/trial-document/) replies with `schema` set to `biomcp.trial-document-text/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.trial-document-text/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_TrialDocumentReadResult](#reply_trialdocumentreadresult). `query` holds [Reply_TrialDocumentGet](#reply_trialdocumentget). `query` repeats the request as BioMCP read it.

### Reply_TrialDocumentReadResult

Read the embedded text of the selected trial PDF.

| Field | Type | Meaning |
| --- | --- | --- |
| `content` | [Reply_Section_TrialDocumentText](#reply_section_trialdocumenttext) | Text or a source failure for a read. |

### Reply_TrialDocumentGet

Read or save a listed trial PDF (25 MiB, 100 pages per read).

| Field | Type | Meaning |
| --- | --- | --- |
| `file` | [Reply_Text](/reference/schemas/types/#reply_text) | Listed PDF name. |
| `find` | [Reply_Text](/reference/schemas/types/#reply_text) | Find a phrase, ignoring case. Optional. |
| `input` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | NCT ID. |
| `page_start` | integer (uint32) | First PDF page (default 1). Optional. |
| `replace` | boolean | Overwrite. Optional. |
| `save` | [Reply_Text](/reference/schemas/types/#reply_text) | Save to a file or folder. Optional. |
| `section_offset` | integer (uint32) | Part or hit offset from 0. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_Section_TrialDocumentText](#reply_section_trialdocumenttext), [Reply_TrialDocumentHit](#reply_trialdocumenthit), [Reply_TrialDocumentText](#reply_trialdocumenttext). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_Section_TrialDocumentText

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialDocumentText](#reply_trialdocumenttext)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_TrialDocumentHit

One passage on a physical page of the posted PDF.

| Field | Type | Meaning |
| --- | --- | --- |
| `page` | integer (uint32) | One-based PDF page, including the cover. |
| `text` | [Reply_DocumentText](/reference/schemas/types/#reply_documenttext) | Verbatim embedded text around the match. |

### Reply_TrialDocumentText

The selected registry document and its bounded embedded text.

| Field | Type | Meaning |
| --- | --- | --- |
| `document` | [Reply_TrialDocument](/reference/schemas/types/#reply_trialdocument) | Original manifest metadata and publisher URL. |
| `hits` | list of [Reply_TrialDocumentHit](#reply_trialdocumenthit) or null | Match passages on a find call. Optional. |
| `text` | [Reply_PdfText](/reference/schemas/types/#reply_pdftext) | Text part, or extraction state and bounds for a find. |
| `version` | string or null | Protocol or plan version printed on the PDF cover, as printed; absent when the cover<br />states none. Optional. |

</details>

## Next

[`biomcp trial document`](/reference/commands/trial-document/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
