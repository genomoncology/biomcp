---
title: Reply of biomcp get pgx (biomcp.pgx-annotation/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-annotation/7."
goal: "Parse the biomcp.pgx-annotation/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-annotation/7
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-annotation/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-annotation/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxAnnotation](#reply_pgxannotation). `query` holds [Reply_PgxAnnotationGet](#reply_pgxannotationget). `query` repeats the request as BioMCP read it.

### Reply_PgxAnnotation

Complete proved base-tier annotation.

| Field | Type | Meaning |
| --- | --- | --- |
| `annotation` | [Reply_PgxAnnotationDetail](#reply_pgxannotationdetail) | Complete [native](/concepts/glossary/#native) base record, including history and genotype text. |
| `header` | [Reply_PgxAnnotationIdentity](#reply_pgxannotationidentity) | Exact selected source identity. |

### Reply_PgxAnnotationGet

Exact single clinical annotation get, with no inferred source or annotation kind.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_ClinPgxAccession](/reference/schemas/types/#reply_clinpgxaccession) | Checked ClinPGx accession, never a shared PaId. |
| `source` | [Reply_PgxSource](/reference/schemas/types/#reply_pgxsource) | Required ClinPGx source. |

### Other types in this reply

4 more types appear only in this reply: [Reply_PgxAllelePhenotype](#reply_pgxallelephenotype), [Reply_PgxAnnotationDetail](#reply_pgxannotationdetail), [Reply_PgxAnnotationHistory](#reply_pgxannotationhistory), [Reply_PgxAnnotationIdentity](#reply_pgxannotationidentity). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_PgxAllelePhenotype

An allele and phenotype entry within a ClinPGx clinical annotation.

| Field | Type | Meaning |
| --- | --- | --- |
| `allele` | string or null | Name of the allele in this annotation entry. Optional. |
| `id` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Published record identifier. |
| `limitedEvidence` | boolean or null | Flag indicating that the evidence is limited from ClinPGx's `limitedEvidence`. Optional. |
| `phenotype` | string or null | Trait or outcome linked to the named allele. Optional. |

### Reply_PgxAnnotationDetail

The full ClinPGx clinical annotation, including its evidence rating, related records and edit history.

| Field | Type | Meaning |
| --- | --- | --- |
| `accessionId` | [Reply_ClinPgxAccession](/reference/schemas/types/#reply_clinpgxaccession) | ClinPGx accession for the annotation from ClinPGx's `accessionId`. |
| `allelePhenotypes` | list of [Reply_PgxAllelePhenotype](#reply_pgxallelephenotype) | Entries pairing alleles with their associated traits or outcomes from ClinPGx's `allelePhenotypes`. Optional. |
| `conflictingVariantAnnotationIds` | list of [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Numeric IDs of variant annotations marked as conflicting from ClinPGx's `conflictingVariantAnnotationIds`. Optional. |
| `history` | list of [Reply_PgxAnnotationHistory](#reply_pgxannotationhistory) | Dated changes recorded for the annotation. Optional. |
| `id` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Published record identifier. |
| `levelOfEvidence` | [Reply_PgxEvidenceTerm](/reference/schemas/types/#reply_pgxevidenceterm) or null | Evidence rating assigned to the clinical annotation from ClinPGx's `levelOfEvidence`. Optional. |
| `location` | [Reply_PgxLocation](/reference/schemas/types/#reply_pgxlocation) or null | The locus and related sequence records covered by the annotation. Optional. |
| `name` | string or null | Title of the full ClinPGx clinical annotation. Optional. |
| `objCls` | string or null | Source object class label from ClinPGx's `objCls`. Optional. |
| `overrideLevel` | boolean or null | Flag indicating an override of the evidence level from ClinPGx's `overrideLevel`. Optional. |
| `overrideLevelDescription` | string or null | Text describing the evidence level override from ClinPGx's `overrideLevelDescription`. Optional. |
| `pediatric` | boolean or null | True when ClinPGx tags the annotation as pediatric. ClinPGx's Pediatric view highlights annotations based on pediatric studies or that may be relevant to children. Optional. |
| `relatedAlleles` | list of [Reply_PgxObjectReference](/reference/schemas/types/#reply_pgxobjectreference) | References to related alleles from ClinPGx's `relatedAlleles`. Optional. |
| `relatedChemicals` | list of [Reply_PgxObjectReference](/reference/schemas/types/#reply_pgxobjectreference) | References to related chemicals from ClinPGx's `relatedChemicals`. Optional. |
| `relatedChemicalsLogic` | string or null | Text describing how the related chemicals are grouped from ClinPGx's `relatedChemicalsLogic`. Optional. |
| `relatedDiseases` | list of [Reply_PgxObjectReference](/reference/schemas/types/#reply_pgxobjectreference) | References to related diseases from ClinPGx's `relatedDiseases`. Optional. |
| `relatedGuidelines` | list of [Reply_PgxObjectReference](/reference/schemas/types/#reply_pgxobjectreference) | References to related guidelines from ClinPGx's `relatedGuidelines`. Optional. |
| `relatedLabels` | list of [Reply_PgxObjectReference](/reference/schemas/types/#reply_pgxobjectreference) | References to related drug labels from ClinPGx's `relatedLabels`. Optional. |
| `score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Numeric score that ClinPGx assigns to the annotation's evidence. Optional. |
| `scoreDetails` | string or null | Text describing the score from ClinPGx's `scoreDetails`. Optional. |
| `types` | list of string | Categories of clinical claims covered by the annotation. Optional. |

### Reply_PgxAnnotationHistory

One change recorded in the history of a ClinPGx annotation.

| Field | Type | Meaning |
| --- | --- | --- |
| `date` | string or null | Date of the history entry as text. Optional. |
| `description` | string or null | Text describing the history entry. Optional. |
| `id` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Published record identifier. |
| `type` | string or null | Source category as text from ClinPGx's `type`. Optional. |
| `version` | integer or null | Integer revision number attached to this history entry. Optional. |

### Reply_PgxAnnotationIdentity

Exact clinical annotation identity, distinct from any genomic allele identity.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_ClinPgxAccession](/reference/schemas/types/#reply_clinpgxaccession) | Selected exact accession. |
| `source` | [Reply_PgxSource](/reference/schemas/types/#reply_pgxsource) | Explicit ClinPGx source. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
