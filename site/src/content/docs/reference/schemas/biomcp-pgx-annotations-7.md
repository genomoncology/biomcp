---
title: Reply of biomcp get pgx (biomcp.pgx-annotations/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-annotations/7."
goal: "Parse the biomcp.pgx-annotations/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-annotations/7
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-annotations/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-annotations/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxAnnotations](#reply_pgxannotations). `query` holds [Reply_PgxGet](/reference/schemas/types/#reply_pgxget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PgxAnnotations

One independent ClinPGx collection, preserving its [native](/concepts/glossary/#native) min-tier shape.

One of these forms:

- `annotation_kind` is `"clinical"`: Complete clinical min rows including location and relationship arrays. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxAnnotationHeader](/reference/schemas/types/#reply_pgxannotationheader), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).
- `annotation_kind` is `"guideline"`: Guideline references without invented full guidance. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxAnnotationReference](#reply_pgxannotationreference), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).
- `annotation_kind` is `"label"`: Label references without invented full guidance. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxAnnotationReference](#reply_pgxannotationreference), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).

### Other types in this reply

One more type appear only in this reply: [Reply_PgxAnnotationReference](#reply_pgxannotationreference). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PgxAnnotationReference

Reference to a ClinPGx annotation without its full evidence and location details.

| Field | Type | Meaning |
| --- | --- | --- |
| `crossReferences` | list of [Reply_PgxUnobserved](/reference/schemas/types/#reply_pgxunobserved) | List of raw cross-reference values from ClinPGx's `crossReferences`. Optional. |
| `id` | [Reply_ClinPgxAccession](/reference/schemas/types/#reply_clinpgxaccession) | Published record identifier. |
| `name` | string or null | Title of the annotation being referenced. Optional. |
| `objCls` | string | Source object class label from ClinPGx's `objCls`. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
