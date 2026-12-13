---
title: Reply of biomcp get drug (biomcp.drug-card/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-card/9."
goal: "Parse the biomcp.drug-card/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-card/9
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) replies with `schema` set to `biomcp.drug-card/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-card/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugCard](#reply_drugcard). `query` holds [Reply_DrugGet](/reference/schemas/types/#reply_drugget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugCard

Exact source identity and explicit [native](/concepts/glossary/#native) links; deeper facts require named sections.

| Field | Type | Meaning |
| --- | --- | --- |
| `alternate_names` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Other names the record gives the drug, as published, of no kind listed beside them; each name appears in one list only. Optional. |
| `available_sections` | list of [Reply_DrugSection](/reference/schemas/types/#reply_drugsection) | Only disclosures available for this selected source identity. Optional. |
| `brand_names` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Names the record types as brand or trade names, and not as official, as published. Optional. |
| `code_names` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Names the record types as research or development codes, and not as official or brand names, as published. Optional. |
| `content_revision` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Revision BioMCP computed for the downloaded file it read, `sha256:` and the file's digest,<br />for a publisher that states no version; never a version the publisher states. Optional. |
| `cross_references` | list of [Reply_DrugIdentityRelation](/reference/schemas/types/#reply_drugidentityrelation) | Explicit source cross-references with their native relation and provenance. Optional. |
| `formulations` | list of [Reply_DrugIdentityRelation](/reference/schemas/types/#reply_drugidentityrelation) | Explicit native formulation links. Optional. |
| `header` | [Reply_DrugHeader](/reference/schemas/types/#reply_drugheader) | Selected source-native identity. |
| `next` | list of [Reply_Step](/reference/schemas/types/#reply_step) | Typed actions preserving exact source and identity. Optional. |
| `official_names` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Names the record types as official, such as INN, USAN, BAN, JAN or FDA names, as published. Optional. |
| `parents` | list of [Reply_DrugIdentityRelation](/reference/schemas/types/#reply_drugidentityrelation) | Explicit native parent links. Optional. |
| `products` | list of [Reply_DrugIdentityRelation](/reference/schemas/types/#reply_drugidentityrelation) | Explicit native product links. Optional. |
| `retrieved` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | Actual retrieval date, separate from source publication or update. Optional. |
| `updated` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Date the publisher states the record was last updated. Optional. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Revision of the whole record as the publisher numbers it. Optional. |

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
