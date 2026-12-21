---
title: Reply of biomcp get variant (biomcp.variant-card/19)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get variant: the
  fields of schema biomcp.variant-card/19."
goal: "Parse the biomcp.variant-card/19 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.variant-card/19
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get variant`](/reference/commands/get-variant/) replies with `schema` set to `biomcp.variant-card/19`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.variant-card/19` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_VariantCard](#reply_variantcard). `query` holds [Reply_VariantGetQuery](#reply_variantgetquery). `query` repeats the request as BioMCP read it.

### Reply_VariantCard

A compact identity card, including every provider candidate and explicit rejection.

| Field | Type | Meaning |
| --- | --- | --- |
| `candidates` | list of [Reply_VariantHeader](/reference/schemas/types/#reply_variantheader) | All retained source identities. Optional. |
| `rejection` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Named input rejection from provider validation or a source-stated transcript gene mismatch. Optional. |
| `resolution` | [Reply_VariantResolution](/reference/schemas/types/#reply_variantresolution) | Identity outcome, without selecting the first candidate. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | Responsible identity source. |

### Reply_VariantGetQuery

Variant request with any assembly default that changed the source request.

| Field | Type | Meaning |
| --- | --- | --- |
| `build` | [Reply_Build](/reference/schemas/types/#reply_build) or null | Assembly<br />MyVariant identity assembly defaults to GRCh38; chromosome genomic HGVS requires an explicit build. Optional. |
| `build_defaulted` | boolean or null | True when BioMCP selected the echoed assembly for MyVariant. Optional. |
| `civic_cursor` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Cursor<br />[Native](/concepts/glossary/#native) CIViC cursor, retained unchanged. Only with section civic or all. Optional. |
| `civic_kind` | [Reply_CivicClaimKind](/reference/schemas/types/#reply_civicclaimkind) or null | Claims<br />Native CIViC claim collection within the selected profile. Only with section civic or all. Optional. |
| `civic_profile` | integer or null | Selected CIViC molecular profile for native claim paging. Only with section civic or all. Optional. |
| `clinvar_kind` | [Reply_ClinvarRecordKind](/reference/schemas/types/#reply_clinvarrecordkind) or null | Kind<br />ClinVar record kind: vcv, rcv or scv (one row per submission per classification area); the section total counts only that kind. Only with section clinvar or all. Optional. |
| `dataset` | string or null | Population lookup scope as dataset selector/release. Optional. |
| `disease` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Disease<br />CIViC disease name text; CIViC matches it natively against evidence and assertion diseases. Only with section civic or all. Optional. |
| `drug` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Drug<br />CIViC therapy name text; CIViC matches it natively against evidence and assertion therapies. Only with section civic or all. Optional. |
| `evidence_level` | list of [Reply_CivicEvidenceLevel](/reference/schemas/types/#reply_civicevidencelevel) | A–E<br />Native CIViC evidence levels; repeat to include several levels.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `evidence_significance` | [Reply_CivicEvidenceSignificance](/reference/schemas/types/#reply_civicevidencesignificance) or null | Significance<br />Native CIViC evidence significance, such as resistance or sensitivityresponse.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `evidence_status` | [Reply_CivicEvidenceStatus](/reference/schemas/types/#reply_civicevidencestatus) or null | Status<br />Defaults to accepted and submitted. Also filters assertions.<br />Only with --source civic on get drug, and the civic section on get variant. Optional. |
| `input` | [Reply_VariantGetLookupInput](/reference/schemas/types/#reply_variantgetlookupinput) | Variant ID, RCV/SCV, or gene and protein. With civic alone, use a CIViC profile ID or exact name. |
| `limit` | integer (uint32) | Candidate rows per page. Optional. |
| `myvariant_index` | [Reply_Build](/reference/schemas/types/#reply_build) or null | MyVariant index used when it differs from the explicitly requested build. Optional. |
| `offset` | integer (uint32) | Candidate rows to skip in source order. Optional. |
| `resolver` | [Reply_VariantResolver](/reference/schemas/types/#reply_variantresolver) | Resolver.<br />Resolver for reference-qualified notation; never repairs the input locally. Optional. |
| `section` | list of [Reply_VariantSection](/reference/schemas/types/#reply_variantsection) | Named source sections; omitted by default. Each calls its own source. all keeps bounded pages and source skips; it never enables a missing key. Optional. |
| `section_limit` | integer (uint32) | Rows per named source section page; omitted uses the native source default. Optional. |
| `section_offset` | integer (uint32) | Source rows to skip independently of identity candidate paging. Optional. |
| `tumor_type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Tumor<br />Explicit tumor context for keyed OncoKB annotation. Optional. |

## Next

[`biomcp get variant`](/reference/commands/get-variant/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
