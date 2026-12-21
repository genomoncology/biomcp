---
title: Reply of biomcp search phenotype (biomcp.phenotype-matches/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search phenotype:
  the fields of schema biomcp.phenotype-matches/2."
goal: "Parse the biomcp.phenotype-matches/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.phenotype-matches/2
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search phenotype`](/reference/commands/search-phenotype/) replies with `schema` set to `biomcp.phenotype-matches/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.phenotype-matches/2` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PhenotypeMatches](#reply_phenotypematches). `query` holds [Reply_PhenotypeSearch](/reference/schemas/types/#reply_phenotypesearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PhenotypeMatches

Monarch's ranked genes or diseases for a set of HP terms, in Monarch's order.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable publisher component terms. Optional. |
| `fetched` | integer or null | Original source retrieval time, distinct from dataset release. Optional. |
| `items` | list of [Reply_PhenotypeMatch](#reply_phenotypematch) | Ranked rows in source order; Monarch scores them, BioMCP does not rerank. Optional. |
| `method` | [Reply_PhenotypeMatchMethod](#reply_phenotypematchmethod) or null | Monarch's own statement of how it scored the rows. Optional. |
| `note` | string or null | What Monarch's stated search mode can leave out of the ranking. Optional. |
| `source_limit` | integer (uint32) | Monarch returns at most this many ranked rows and no further pages; an entity outside them is unranked here, not absent from Monarch. |
| `terms` | list of [Reply_PhenotypeMatchTerm](#reply_phenotypematchterm) | The queried HP terms with the labels Monarch matched, in caller order. Optional. |

### Other types in this reply

4 more types appear only in this reply: [Reply_PhenotypeBestMatch](#reply_phenotypebestmatch), [Reply_PhenotypeMatch](#reply_phenotypematch), [Reply_PhenotypeMatchMethod](#reply_phenotypematchmethod), [Reply_PhenotypeMatchTerm](#reply_phenotypematchterm). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_PhenotypeBestMatch

One queried term's best match within a ranked [entity](/concepts/progressive-disclosure/).

| Field | Type | Meaning |
| --- | --- | --- |
| `ancestor` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Most informative common ancestor of the two terms. Optional. |
| `ancestor_label` | string or null | Monarch label of that ancestor. Optional. |
| `matched` | [Reply_Curie](/reference/schemas/types/#reply_curie) | The entity's phenotype that matched it best. |
| `matched_label` | string or null | Monarch label of the matched phenotype. Optional. |
| `score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Monarch's score for this pair under the stated metric. Optional. |
| `term` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Queried HP term. |

### Reply_PhenotypeMatch

One ranked Monarch entity and why it matched.

| Field | Type | Meaning |
| --- | --- | --- |
| `best_matches` | list of [Reply_PhenotypeBestMatch](#reply_phenotypebestmatch) | Each queried term's best-matching entity phenotype, as Monarch reports it. Optional. |
| `category` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Monarch entity category. Optional. |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Monarch entity identity, such as an HGNC gene or a MONDO disease. |
| `label` | string or null | Monarch entity name. Optional. |
| `object_to_subject_score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Monarch's average of the queried terms' best matches to the entity. Optional. |
| `rank` | integer (uint32) | One-based position in Monarch's order. |
| `score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) | Monarch's ranking score under the stated metric and directionality. |
| `subject_to_object_score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Monarch's average of the entity's phenotypes' best matches to the set. Optional. |

### Reply_PhenotypeMatchMethod

Monarch's stated search settings, unchanged.

| Field | Type | Meaning |
| --- | --- | --- |
| `directionality` | string or null | Which best matches Monarch averaged into the score. Optional. |
| `engine` | string or null | Monarch engine that served the search. Optional. |
| `information_content` | string or null | Where Monarch's information content comes from. Optional. |
| `metric` | string or null | Similarity metric Monarch used. Optional. |
| `search_mode` | string or null | Monarch candidate selection; hybrid scores only a Jaccard-prefiltered set, so a richly annotated entity can be left out. Optional. |

### Reply_PhenotypeMatchTerm

One queried HP term and the label Monarch matched for it.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_HpId](/reference/schemas/types/#reply_hpid) | Queried HP term. |
| `label` | string or null | Monarch label; absent when Monarch has no such term. Optional. |

</details>

## Next

[`biomcp search phenotype`](/reference/commands/search-phenotype/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
