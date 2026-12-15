---
title: Reply of biomcp get pgx (biomcp.pgx-recommendations/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-recommendations/7."
goal: "Parse the biomcp.pgx-recommendations/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-recommendations/7
kind: reference
verified: 2026-12-15
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-recommendations/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-recommendations/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxRecommendations](#reply_pgxrecommendations). `query` holds [Reply_PgxGet](/reference/schemas/types/#reply_pgxget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PgxRecommendations

Independent recommendation contracts preserve [native](/concepts/glossary/#native) table and view shapes.

One of these forms:

- `representation` is `"view"`: Gene-keyed recommendation_view with native names and no inferred drug ID. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxRecommendation](#reply_pgxrecommendation), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).
- `representation` is `"table"`: Exact drug selector uses the distinct native recommendation table. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxDrugRecommendation](#reply_pgxdrugrecommendation), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)), `phenotypes` (list of [Reply_PgxPhenotypeRows](#reply_pgxphenotyperows), optional).

### Other types in this reply

4 more types appear only in this reply: [Reply_PgxDrugRecommendation](#reply_pgxdrugrecommendation), [Reply_PgxPhenotype](#reply_pgxphenotype), [Reply_PgxPhenotypeRows](#reply_pgxphenotyperows), [Reply_PgxRecommendation](#reply_pgxrecommendation). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_PgxDrugRecommendation

CPIC recommendation for a specific drug, with its lookup values and recommendation details.

| Field | Type | Meaning |
| --- | --- | --- |
| `activityscore` | object or null | Activity score values for the gene results used by the recommendation, keyed by gene. Optional. |
| `allelestatus` | object or null | Allele status text keyed by gene. Optional. |
| `alternatedrugavailable` | boolean or null | Flag indicating whether an alternate drug is available. Optional. |
| `classification` | string or null | Strength category assigned to the prescribing recommendation. Optional. |
| `comments` | string or null | Comments supplied by CPIC. Optional. |
| `dosinginformation` | boolean or null | Flag indicating whether dosing information is available. Optional. |
| `drugid` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Drug identifier in prefix:local form. |
| `drugrecommendation` | string or null | CPIC prescribing guidance for the drug and matched gene results. Optional. |
| `guidelineid` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) or null | Numeric guideline identifier. Optional. |
| `id` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Numeric recommendation row identifier. |
| `implications` | object or null | Implication text keyed by gene. Optional. |
| `lookupkey` | object | Gene result CPIC matches to select this recommendation, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status. |
| `otherprescribingguidance` | boolean or null | Flag indicating whether other prescribing guidance is available. Optional. |
| `phenotypes` | object or null | Phenotype labels keyed by gene. Optional. |
| `population` | string or null | Population to which the recommendation applies. Optional. |
| `version` | integer or null | Integer revision of this CPIC record. Optional. |

### Reply_PgxPhenotype

A phenotype as CPIC words it for one gene, such as Poor Metabolizer; wording CPIC adds later is kept as text.

Type: string.

### Reply_PgxPhenotypeRows

One phenotype CPIC lists for the gene and drug, with its count of recommendation rows.

| Field | Type | Meaning |
| --- | --- | --- |
| `phenotype` | [Reply_PgxPhenotype](#reply_pgxphenotype) | Native phenotype text for the gene; filter with --phenotype. |
| `rows` | integer (uint32) | Recommendation rows with this phenotype, across all pages. |

### Reply_PgxRecommendation

CPIC prescribing recommendation matched by a gene-keyed lookup.

| Field | Type | Meaning |
| --- | --- | --- |
| `activityscore` | object or null | Activity score values for the gene results used by the recommendation, keyed by gene. Optional. |
| `classification` | string or null | Strength category assigned to the prescribing recommendation. Optional. |
| `comments` | string or null | Comments supplied by CPIC. Optional. |
| `drugname` | string or null | Name of the drug to which the record applies. Optional. |
| `drugrecommendation` | string or null | CPIC prescribing guidance for the drug and matched gene results. Optional. |
| `guidelinename` | string or null | Title of the CPIC prescribing guideline covering the record. Optional. |
| `guidelineurl` | string or null | Web address of the published CPIC prescribing guideline. Optional. |
| `implications` | object or null | Implication text keyed by gene. Optional. |
| `lookupkey` | object | Gene result CPIC matches to select this recommendation, keyed by gene: a phenotype such as Poor Metabolizer, an activity score, or an allele status. |
| `phenotypes` | object or null | Phenotype labels keyed by gene. Optional. |
| `population` | string or null | Population to which the recommendation applies. Optional. |
| `recommendationid` | [Reply_SourceIdentifier_int64](/reference/schemas/types/#reply_sourceidentifier_int64) | Numeric recommendation identifier. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
