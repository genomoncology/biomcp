---
title: Reply of biomcp author papers (biomcp.orcid-works/10)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp author papers: the
  fields of schema biomcp.orcid-works/10."
goal: "Parse the biomcp.orcid-works/10 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.orcid-works/10
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp author papers`](/reference/commands/author-papers/) replies with `schema` set to `biomcp.orcid-works/10`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.orcid-works/10` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_OrcidWorks](#reply_orcidworks). `query` holds [Reply_AuthorPapersQuery](/reference/schemas/types/#reply_authorpapersquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_OrcidWorks

Locally paged groups from one complete public ORCID works reply.

| Field | Type | Meaning |
| --- | --- | --- |
| `author` | [Reply_OrcidId](#reply_orcidid) | Requested exact ORCID record. |
| `collection_scope` | [Reply_OrcidWorksScope](#reply_orcidworksscope) | The whole source reply supplies every local page. |
| `groups` | list of [Reply_OrcidWorkGroup](#reply_orcidworkgroup) | Whole groups in [native](/concepts/glossary/#native) order, with every public assertion. Optional. |
| `observed_groups` | integer (uint64) | Observed groups in the complete received reply, never a publication total. |

### Other types in this reply

8 more types appear only in this reply: [Reply_OrcidAssertionSource](#reply_orcidassertionsource), [Reply_OrcidClientId](#reply_orcidclientid), [Reply_OrcidExternalId](#reply_orcidexternalid), [Reply_OrcidId](#reply_orcidid), [Reply_OrcidPublicVisibility](#reply_orcidpublicvisibility), [Reply_OrcidWorkAssertion](#reply_orcidworkassertion), [Reply_OrcidWorkGroup](#reply_orcidworkgroup), [Reply_OrcidWorksScope](#reply_orcidworksscope). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_OrcidAssertionSource

Source and assertion origin remain distinct provider claims.

| Field | Type | Meaning |
| --- | --- | --- |
| `assertion_origin_client_id` | [Reply_OrcidClientId](#reply_orcidclientid) or null | Identifier of the client application identified as the assertion's origin. Optional. |
| `assertion_origin_name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name displayed for the origin of the work assertion. Optional. |
| `assertion_origin_orcid` | [Reply_OrcidId](#reply_orcidid) or null | ORCID iD of the person identified as the origin of the assertion. Optional. |
| `source_client_id` | [Reply_OrcidClientId](#reply_orcidclientid) or null | Identifier of the ORCID client application that supplied the assertion. Optional. |
| `source_name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name displayed for the person or application supplying the assertion. Optional. |
| `source_orcid` | [Reply_OrcidId](#reply_orcidid) or null | ORCID iD of the person who supplied the work assertion. Optional. |

### Reply_OrcidClientId

A checked native ORCID client application identifier. The parser additionally validates ORCID checksums for legacy numeric identifiers.

Type: string.

### Reply_OrcidExternalId

Identifier for a work in a database outside ORCID, with its relationship to the work.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) | Identifier as written in the external database's scheme. |
| `namespace` | [Reply_SourceIdentifierNamespace](/reference/schemas/types/#reply_sourceidentifiernamespace) | Identifier scheme assigned in ORCID's `external-id-type`, such as DOI. |
| `relationship` | [Reply_Text](/reference/schemas/types/#reply_text) | How the identifier relates to the work, such as identifying the work itself or a containing work. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Link to the record named by the external identifier. Optional. |

### Reply_OrcidId

A checksummed ORCID iD, identifying only the requested ORCID record. The parser additionally validates the ISO 7064 checksum.

Type: string.

### Reply_OrcidPublicVisibility

Only public source visibility is admitted; legacy uppercase is an alias.

Values: `public`, `PUBLIC`.

### Reply_OrcidWorkAssertion

One public work summary within an ORCID work group. Each summary remains a separate assertion.

| Field | Type | Meaning |
| --- | --- | --- |
| `display_index` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Display order value stored as text in the assertion. Optional. |
| `external_ids` | list of [Reply_OrcidExternalId](#reply_orcidexternalid) | External work identifiers attached to this assertion, in source order. Optional. |
| `journal_title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name of the journal that published this work. Optional. |
| `publication_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Publication date with the stated year, month or day precision. Optional. |
| `put_code` | integer (uint64) | Source assertion identifier scoped to this ORCID record. |
| `source` | [Reply_OrcidAssertionSource](#reply_orcidassertionsource) or null | Attribution for the submitter and origin of the assertion. Optional. |
| `subtitle` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Subtitle of the work in this ORCID summary. Optional. |
| `title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Title given to the work in this ORCID summary. Optional. |
| `translated_title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Translated title supplied for this work. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address given for the work in the summary. Optional. |
| `visibility` | [Reply_OrcidPublicVisibility](#reply_orcidpublicvisibility) | Only public assertions belong to this product. |
| `work_type` | [Reply_Text](/reference/schemas/types/#reply_text) | ORCID's classification of the work, such as journal article or dataset. Optional. |

### Reply_OrcidWorkGroup

An ORCID work group containing one or more assertions about a work.

| Field | Type | Meaning |
| --- | --- | --- |
| `assertions` | list of [Reply_OrcidWorkAssertion](#reply_orcidworkassertion) | Public summaries in the order listed by ORCID within the group. Optional. |
| `external_ids` | list of [Reply_OrcidExternalId](#reply_orcidexternalid) | External identifiers attached to the group itself, in source order. Optional. |

### Reply_OrcidWorksScope

Scope of one received ORCID collection.

Values: `whole-public-works-reply`.

</details>

## Next

[`biomcp author papers`](/reference/commands/author-papers/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
