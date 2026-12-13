---
title: Reply of biomcp author papers (biomcp.author-paper-details/8)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp author papers: the
  fields of schema biomcp.author-paper-details/8."
goal: "Parse the biomcp.author-paper-details/8 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.author-paper-details/8
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp author papers`](/reference/commands/author-papers/) replies with `schema` set to `biomcp.author-paper-details/8`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.author-paper-details/8` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AuthorPaperDetails](#reply_authorpaperdetails). `query` holds [Reply_AuthorPapersQuery](/reference/schemas/types/#reply_authorpapersquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AuthorPaperDetails

Detailed metadata for the same [native](/concepts/glossary/#native) indexed-paper window.

| Field | Type | Meaning |
| --- | --- | --- |
| `author` | [Reply_AuthorId](/reference/schemas/types/#reply_authorid) | Requested provider record. |
| `items` | list of [Reply_AuthorPaperDetail](#reply_authorpaperdetail) | Original source order; no native corpus total is claimed. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_AuthorByline](#reply_authorbyline), [Reply_AuthorPaperAccess](#reply_authorpaperaccess), [Reply_AuthorPaperDetail](#reply_authorpaperdetail). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_AuthorByline

One source byline row; repeated display names remain separate.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_SemanticScholarAuthorId](/reference/schemas/types/#reply_semanticscholarauthorid) or null | Source author ID when supplied. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name shown for this author on the byline. Optional. |

### Reply_AuthorPaperAccess

Access status and links for the paper as recorded by Semantic Scholar. Reuse rights depend on the license.

| Field | Type | Meaning |
| --- | --- | --- |
| `disclaimer` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Text describing caveats on the PDF or its availability. Optional. |
| `license` | [Reply_Text](/reference/schemas/types/#reply_text) or null | License label supplied for the PDF. Optional. |
| `status` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Access category for the PDF as recorded by Semantic Scholar. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address for the paper's PDF. Optional. |

### Reply_AuthorPaperDetail

Detailed metadata for an indexed paper, including publication and citation information.

| Field | Type | Meaning |
| --- | --- | --- |
| `abstract_text` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Source abstract when available. Optional. |
| `authors` | list of [Reply_AuthorByline](#reply_authorbyline) or null | Authors in byline order as indexed. The list may be incomplete. Optional. |
| `citation_count` | integer or null | Number of citations to this paper counted by Semantic Scholar. Optional. |
| `fields_of_study` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Subject areas assigned to the paper by Semantic Scholar. Optional. |
| `header` | [Reply_AuthorPaperHeader](/reference/schemas/types/#reply_authorpaperheader) | Same compact paper identity. |
| `influential_citation_count` | integer or null | Number of citations to this paper classified as influential by Semantic Scholar. Optional. |
| `is_open_access` | boolean or null | Whether Semantic Scholar marks the paper as open access. Optional. |
| `open_access_pdf` | [Reply_AuthorPaperAccess](#reply_authorpaperaccess) or null | Access status, license and URL for the PDF when supplied. Optional. |
| `publication_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Publication date with the precision supplied by Semantic Scholar. Optional. |
| `publication_types` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Publication categories for the paper, such as journal article or review. Optional. |
| `reference_count` | integer or null | Number of references cited by this paper that Semantic Scholar counts. Optional. |

</details>

## Next

[`biomcp author papers`](/reference/commands/author-papers/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
