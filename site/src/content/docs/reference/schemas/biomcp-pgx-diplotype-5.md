---
title: Reply of biomcp get pgx (biomcp.pgx-diplotype/5)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-diplotype/5."
goal: "Parse the biomcp.pgx-diplotype/5 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-diplotype/5
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-diplotype/5`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-diplotype/5` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxDiplotype](#reply_pgxdiplotype). `query` holds [Reply_PgxGet](/reference/schemas/types/#reply_pgxget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PgxDiplotype

Every source-returned mapping for the exact declared expression.

| Field | Type | Meaning |
| --- | --- | --- |
| `diplotypes` | list of [Reply_PgxDiplotypeResult](#reply_pgxdiplotyperesult) | Zero, one or multiple [native](/concepts/glossary/#native) mappings; never a selected patient phenotype. Optional. |
| `header` | [Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader) | Explicit gene and source. |

### Other types in this reply

One more type appear only in this reply: [Reply_PgxDiplotypeResult](#reply_pgxdiplotyperesult). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PgxDiplotypeResult

CPIC lookup result describing a diplotype, its allele functions and the resulting gene-level activity or phenotype.

| Field | Type | Meaning |
| --- | --- | --- |
| `activityvalue1` | string or null | Activity value for the first allele as text. Optional. |
| `activityvalue2` | string or null | Activity value for the second allele as text. Optional. |
| `consultationtext` | string or null | Consultation text supplied by CPIC. Optional. |
| `description` | string or null | Description of the diplotype result. Optional. |
| `diplotype` | string | Pair of alleles used for the CPIC lookup. |
| `diplotypekey` | object or null | Allele counts grouped by gene and allele label. Optional. |
| `ehrpriority` | string or null | Electronic health record priority text. Optional. |
| `function1` | string or null | Function label for the first allele. Optional. |
| `function2` | string or null | Function label for the second allele. Optional. |
| `generesult` | string or null | Gene-level result associated with the diplotype, such as a metabolizer phenotype. Optional. |
| `genesymbol` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) | Gene symbol supplied by CPIC. |
| `lookupkey` | object or null | Gene result CPIC uses to look up recommendations for this diplotype, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status. Optional. |
| `totalactivityscore` | string or null | Combined activity score for the two alleles, stored as text. Optional. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
