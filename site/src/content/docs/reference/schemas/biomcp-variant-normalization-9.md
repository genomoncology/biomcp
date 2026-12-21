---
title: Reply of biomcp variant normalize (biomcp.variant-normalization/9)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp variant normalize:
  the fields of schema biomcp.variant-normalization/9."
goal: "Parse the biomcp.variant-normalization/9 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.variant-normalization/9
kind: reference
verified: 2026-12-12
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp variant normalize`](/reference/commands/variant-normalize/) replies with `schema` set to `biomcp.variant-normalization/9`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.variant-normalization/9` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_VariantNormalization](#reply_variantnormalization). `query` holds [Reply_VariantNormalize](#reply_variantnormalize). `query` repeats the request as BioMCP read it.

### Reply_VariantNormalization

Independent service results without local correction or transcript selection.

| Field | Type | Meaning |
| --- | --- | --- |
| `results` | list of [Reply_NormalizationResult](#reply_normalizationresult) | Service results in declared order. Optional. |

### Reply_VariantNormalize

Send unchanged reference-qualified notation to explicitly named services.

| Field | Type | Meaning |
| --- | --- | --- |
| `build` | [Reply_Build](/reference/schemas/types/#reply_build) or null | Caller assembly; required when VariantValidator is selected. Optional. |
| `hgvs` | string | Reference-qualified HGVS, or chromosome genomic HGVS with an explicit build for CAR.<br />Checked for reference and syntax only; no full HGVS parser. After a reference<br />mismatch, VariantValidator names the gene's transcripts where the base fits. |
| `limit` | integer (uint32) | Source mapping rows per service, with typed continuation for remaining rows. Optional. |
| `offset` | integer (uint32) | Source mapping rows to skip per service. Optional. |
| `source` | [Reply_NormalizationSource](#reply_normalizationsource) | Explicit service; all preserves independent results without consensus. |

### Other types in this reply

6 more types appear only in this reply: [Reply_HgvsNormalizationField](#reply_hgvsnormalizationfield), [Reply_HgvsNormalizationMessage](#reply_hgvsnormalizationmessage), [Reply_HgvsTranscriptFit](#reply_hgvstranscriptfit), [Reply_NormalizationMessage](#reply_normalizationmessage), [Reply_NormalizationResult](#reply_normalizationresult), [Reply_NormalizationSource](#reply_normalizationsource). Open the list below to read their fields.

<details>
<summary>Fields of the 6 other types</summary>

### Reply_HgvsNormalizationField

One row of a normalization service's mapping or version output: the provider's field name or assembly label and its unchanged text.

| Field | Type | Meaning |
| --- | --- | --- |
| `field` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | [Native](/concepts/glossary/#native) field path or assembly label. |
| `value` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | Unchanged source text, often an HGVS description. |

### Reply_HgvsNormalizationMessage

The body of one message a normalization service returns about an HGVS description, unchanged with its whitespace.

Type: string.

### Reply_HgvsTranscriptFit

One transcript where VariantValidator found the given reference base, with its genomic description of the same change.

| Field | Type | Meaning |
| --- | --- | --- |
| `genomic` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | VariantValidator's genomic description on the requested assembly; transcripts with the<br />same genomic description are one allele. Optional. |
| `hgvs` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | VariantValidator's transcript description of the change. |

### Reply_NormalizationMessage

Provider warning, error or informational message.

| Field | Type | Meaning |
| --- | --- | --- |
| `category` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) | Native message category. |
| `code` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | Native code when supplied. Optional. |
| `text` | [Reply_HgvsNormalizationMessage](#reply_hgvsnormalizationmessage) | Unchanged message body, including whitespace. |

### Reply_NormalizationResult

One provider's own descriptions, messages and version metadata.

| Field | Type | Meaning |
| --- | --- | --- |
| `corrected` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | Source corrected description, without local edits. Optional. |
| `fits` | list of [Reply_HgvsTranscriptFit](#reply_hgvstranscriptfit) | After the service reports a reference mismatch, the same change on the gene's other<br />RefSeq transcripts where VariantValidator found the given reference base. Optional. |
| `hgvs` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | The description these statements resolve when it is not the one asked about: a<br />transcript where VariantValidator found the given reference base. Optional. |
| `mappings` | list of [Reply_HgvsNormalizationField](#reply_hgvsnormalizationfield) | Mapping rows in native service order, labeled by their provider field. Optional. |
| `messages` | list of [Reply_NormalizationMessage](#reply_normalizationmessage) | Provider messages with original codes, text and category. Optional. |
| `normalized` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | Source normalized description, without local edits. Optional. |
| `outcome` | [Reply_VariantResolution](/reference/schemas/types/#reply_variantresolution) | Provider outcome; warning rejection remains distinct from transport failure. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | Responsible service. |
| `total_mappings` | integer (uint32) | Count before mapping pagination. |
| `total_messages` | integer (uint32) | Count before provider message pagination. Optional. |
| `version` | list of [Reply_HgvsNormalizationField](#reply_hgvsnormalizationfield) | Version fields exactly as returned; absent when the service states none. Optional. |

### Reply_NormalizationSource

Explicit normalization service selection.

Values: `car`, `mutalyzer`, `variantvalidator`, `all`.

</details>

## Next

[`biomcp variant normalize`](/reference/commands/variant-normalize/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
