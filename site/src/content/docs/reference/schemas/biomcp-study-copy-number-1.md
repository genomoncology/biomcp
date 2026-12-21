---
title: Reply of biomcp get study (biomcp.study-copy-number/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get study: the
  fields of schema biomcp.study-copy-number/1."
goal: "Parse the biomcp.study-copy-number/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.study-copy-number/1
kind: reference
verified: 2026-12-10
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get study`](/reference/commands/get-study/) replies with `schema` set to `biomcp.study-copy-number/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.study-copy-number/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_StudyCopyNumber](#reply_studycopynumber). `query` holds [Reply_StudyGet](/reference/schemas/types/#reply_studyget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_StudyCopyNumber

cBioPortal's own sample counts for one gene's amplification and deep-deletion calls in one discrete copy-number (GISTIC) profile, with the time BioMCP read them.

| Field | Type | Meaning |
| --- | --- | --- |
| `acquired` | integer or null | Source acquisition time. Optional. |
| `amplified` | integer (uint32) | cBioPortal's `numberOfSamplesWithAlterationInGene` for call 2, high-level amplification;<br />0 when cBioPortal omits it, as it does when no sample has the call. |
| `deep_deleted` | integer (uint32) | cBioPortal's `numberOfSamplesWithAlterationInGene` for call -2, deep (homozygous) deletion;<br />0 when cBioPortal omits it, as it does when no sample has the call. |
| `entrez_gene_id` | [Reply_NcbiGeneId](/reference/schemas/types/#reply_ncbigeneid) | NCBI Gene identifier cBioPortal counted. |
| `molecular_profile_id` | [Reply_StudyProfileId](/reference/schemas/types/#reply_studyprofileid) | Discrete copy-number profile the counts come from. |
| `number_of_samples` | integer (uint32) | cBioPortal's `numberOfSamples`: samples in the profile. |
| `study_id` | [Reply_StudyId](/reference/schemas/types/#reply_studyid) | cBioPortal study that owns the profile. |

## Next

[`biomcp get study`](/reference/commands/get-study/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
