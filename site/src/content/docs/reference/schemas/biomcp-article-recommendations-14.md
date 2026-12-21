---
title: Reply of biomcp article recommendations (biomcp.article-recommendations/14)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp article
  recommendations: the fields of schema biomcp.article-recommendations/14."
goal: "Parse the biomcp.article-recommendations/14 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.article-recommendations/14
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp article recommendations`](/reference/commands/article-recommendations/) replies with `schema` set to `biomcp.article-recommendations/14`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.article-recommendations/14` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ArticleRecommendations](#reply_articlerecommendations). `query` holds [Reply_ArticleRecommend](#reply_articlerecommend). `query` repeats the request as BioMCP read it.

### Reply_ArticleRecommendations

Source-[native](/concepts/glossary/#native) recommendation page.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ArticleRecommendationRow](#reply_articlerecommendationrow) | Papers in provider order, without a local topic filter. Optional. |
| `notice` | [Reply_EvidenceNotice](/reference/schemas/types/#reply_evidencenotice) or null | Successful zero-result explanation. Optional. |
| `scope` | string | Provider's default [pool](/concepts/glossary/#pool), stated without a clinical relevance claim. |

### Reply_ArticleRecommend

Recommendations in the provider's recent-paper pool order.

| Field | Type | Meaning |
| --- | --- | --- |
| `limit` | integer (uint32) | Maximum recommendations requested, in native order. Optional. |
| `negative` | list of [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | Up to ten negative papers: PubMed IDs, PMC IDs or DOIs. Optional. |
| `offset` | integer (uint32) | Stored recommendations to skip. Optional. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Fixed recommendation pool. Optional. |
| `seeds` | list of [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | One to ten positive papers: PubMed IDs, PMC IDs or DOIs. |

### Other types in this reply

One more type appear only in this reply: [Reply_ArticleRecommendationRow](#reply_articlerecommendationrow). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_ArticleRecommendationRow

One recommended paper in provider order, including a summary hole.

| Field | Type | Meaning |
| --- | --- | --- |
| `found_by` | object | Native one-based source positions, disclosed only for multiple sources. Optional. |
| `header` | [Reply_ArticleCitation](/reference/schemas/types/#reply_articlecitation) or null | Citation metadata when accepted. Optional. |
| `key` | [Reply_ArticleIdentity](/reference/schemas/types/#reply_articleidentity) | The paper's preferred checked identifier when the provider supplies one: its PMID, else its<br />PMCID, DOI, Europe PMC ID or Semantic Scholar paper ID, in that order. Optional. |
| `license` | [Reply_License](/reference/schemas/types/#reply_license) or null | License the archive states for the paper, even when it does not count it as open access. Optional. |
| `license_not_checked` | boolean | True on a search row whose licence was not checked; only the Europe PMC lookup reads licences. Optional. |
| `open_access` | boolean or null | Whether the archive counts the paper as open access; archives define this differently,<br />and it is not a license. Optional. |
| `open_access_not_checked` | boolean | True on a search row whose open-access flag was not checked or could not be read. Optional. |
| `open_access_source` | [Reply_Source](/reference/schemas/types/#reply_source) or null | `pubmed`: in PubMed Central's open-access subset, per NCBI's filter; `europepmc`: Europe PMC's flag. Optional. |
| `pmid` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) | The selected PMID, retained when summary mapping fails. Optional. |
| `sentence` | [Reply_ArticleSentence](/reference/schemas/types/#reply_articlesentence) or null | First matching sentence in LitSense2 provider order. Optional. |
| `text_withheld` | [Reply_WithheldArticleText](/reference/schemas/types/#reply_withheldarticletext) or null | Record-owned text was not admitted under the current use policy. Optional. |

</details>

## Next

[`biomcp article recommendations`](/reference/commands/article-recommendations/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
