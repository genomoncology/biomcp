---
title: Reply of biomcp trial document (biomcp.trial-document/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp trial document: the
  fields of schema biomcp.trial-document/9."
goal: "Parse the biomcp.trial-document/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.trial-document/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp trial document`](/reference/commands/trial-document/) replies with `schema` set to `biomcp.trial-document/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.trial-document/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_TrialDocumentResult](#reply_trialdocumentresult). `query` holds [Reply_TrialDocumentSaveQuery](#reply_trialdocumentsavequery). `query` repeats the request as BioMCP read it.

### Reply_TrialDocumentResult

Original trial PDF download.

| Field | Type | Meaning |
| --- | --- | --- |
| `file` | [Reply_Section_TrialDocumentSaved](#reply_section_trialdocumentsaved) | Saved receipt, confirmed absence, or a source failure. |

### Reply_TrialDocumentSaveQuery

The exact trial document and destination echoed by an original-byte save.

| Field | Type | Meaning |
| --- | --- | --- |
| `file` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact filename from the registry manifest. |
| `input` | [Reply_NctId](/reference/schemas/types/#reply_nctid) | Exact registry identity. |
| `replace` | boolean | Replace an existing file only when explicitly requested. Optional. |
| `save` | [Reply_Text](/reference/schemas/types/#reply_text) | Caller-owned file or existing folder. |

### Other types in this reply

2 more types appear only in this reply: [Reply_Section_TrialDocumentSaved](#reply_section_trialdocumentsaved), [Reply_TrialDocumentSaved](#reply_trialdocumentsaved). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_Section_TrialDocumentSaved

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_TrialDocumentSaved](#reply_trialdocumentsaved)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_TrialDocumentSaved

Receipt for exactly the original source bytes written by the caller.

| Field | Type | Meaning |
| --- | --- | --- |
| `bytes` | integer (uint64) | Saved byte count. |
| `document` | [Reply_TrialDocument](/reference/schemas/types/#reply_trialdocument) | Original manifest metadata and publisher URL. |
| `path` | [Reply_Text](/reference/schemas/types/#reply_text) | Absolute caller-owned path. |
| `sha256` | [Reply_Text](/reference/schemas/types/#reply_text) | SHA-256 of the complete saved bytes. |

</details>

## Next

[`biomcp trial document`](/reference/commands/trial-document/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
