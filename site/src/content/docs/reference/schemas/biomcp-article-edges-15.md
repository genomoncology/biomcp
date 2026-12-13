---
title: Reply of biomcp article citations (biomcp.article-edges/15)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp article citations:
  the fields of schema biomcp.article-edges/15."
goal: "Parse the biomcp.article-edges/15 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.article-edges/15
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp article citations`](/reference/commands/article-citations/) and [`biomcp article references`](/reference/commands/article-references/) reply with `schema` set to `biomcp.article-edges/15`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.article-edges/15` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ArticleEdgePage](#reply_articleedgepage). `query` holds [Reply_ArticleEdges](#reply_articleedges). `query` repeats the request as BioMCP read it.

### Reply_ArticleEdgePage

A page of citing or referenced papers.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ArticleItem](#reply_articleitem) | Papers in the fixed edge [pool](/concepts/glossary/#pool). Optional. |
| `order` | [Reply_EdgeOrder](#reply_edgeorder) or null | How the pool is ordered: iCite pools list the most-cited papers first by `counts.cited_by`. Optional. |

### Reply_ArticleEdges

Page the citing or referenced PubMed papers of one checked PMID.

| Field | Type | Meaning |
| --- | --- | --- |
| `limit` | integer (uint32) | Maximum papers on one page. Optional. |
| `offset` | integer (uint32) | Number of pool items to skip. Optional. |
| `pmid` | [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | PMID, PMC or DOI; iCite accepts only a PMID. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Fixed snapshot from an earlier page. Optional. |
| `source` | [Reply_EdgeSource](#reply_edgesource) | Graph provider; default iCite.<br />iCite lists the most-cited papers first by `counts.cited_by`; Semantic Scholar keeps its own order. Optional. |

### Other types in this reply

5 more types appear only in this reply: [Reply_ArticleItem](#reply_articleitem), [Reply_Capped_CitationContext](#reply_capped_citationcontext), [Reply_CitationContext](#reply_citationcontext), [Reply_EdgeOrder](#reply_edgeorder), [Reply_EdgeSource](#reply_edgesource). Open the list below to read their fields.

<details>
<summary>Fields of the 5 other types</summary>

### Reply_ArticleItem

One original pool position, including a summary hole.

| Field | Type | Meaning |
| --- | --- | --- |
| `context_license` | [Reply_License](/reference/schemas/types/#reply_license) or null | Record-owned license of the citing paper that supplied context text. Optional. |
| `contexts` | [Reply_Capped_CitationContext](#reply_capped_citationcontext) or null | First citation context and the source's complete context count. Optional. |
| `counts` | [Reply_ArticleCitationCounts](/reference/schemas/types/#reply_articlecitationcounts) or null | iCite's counts for the paper, only under citation ordering. Optional. |
| `found_by` | object | [Native](/concepts/glossary/#native) one-based source positions, disclosed only for multiple sources. Optional. |
| `header` | [Reply_ArticleCitation](/reference/schemas/types/#reply_articlecitation) or null | Citation metadata when accepted. Optional. |
| `influential` | boolean or null | Whether the index marks the citation as influential; absent is not false. Optional. |
| `intents` | list of [Reply_CitationIntent](/reference/schemas/types/#reply_citationintent) or null | Reasons the index gives for the citation, in its order; absent means it reported none. Optional. |
| `key` | [Reply_ArticleIdentity](/reference/schemas/types/#reply_articleidentity) | The paper's preferred checked identifier when the provider supplies one: its PMID, else its<br />PMCID, DOI, Europe PMC ID or Semantic Scholar paper ID, in that order. Optional. |
| `license` | [Reply_License](/reference/schemas/types/#reply_license) or null | License the archive states for the paper, even when it does not count it as open access. Optional. |
| `license_not_checked` | boolean | True on a search row whose licence was not checked; only the Europe PMC lookup reads licences. Optional. |
| `open_access` | boolean or null | Whether the archive counts the paper as open access; archives define this differently,<br />and it is not a license. Optional. |
| `open_access_not_checked` | boolean | True on a search row whose open-access flag was not checked or could not be read. Optional. |
| `open_access_source` | [Reply_Source](/reference/schemas/types/#reply_source) or null | `pubmed`: in PubMed Central's open-access subset, per NCBI's filter; `europepmc`: Europe PMC's flag. Optional. |
| `pmid` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) | The selected PMID, retained when summary mapping fails. Optional. |
| `sentence` | [Reply_ArticleSentence](/reference/schemas/types/#reply_articlesentence) or null | First matching sentence in LitSense2 provider order. Optional. |
| `text_withheld` | [Reply_WithheldArticleText](/reference/schemas/types/#reply_withheldarticletext) or null | Record-owned text was not admitted under the current use policy. Optional. |
| `unlisted_intents` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Reasons the index gives that are not a listed intent, as it spells them, in its order. Optional. |

### Reply_Capped_CitationContext

A list cut to a maximum length. `total` counts the items before the cut.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_CitationContext](#reply_citationcontext) | The items, in the source's order. Optional. |
| `total` | integer (uint64) | How many distinct items there were before the cut. |

### Reply_CitationContext

A passage of a citing paper that carries a citation, unchanged as a citation index supplies it.

Type: string.

### Reply_EdgeOrder

How the papers of an edge pool are ordered.

Values: `most-cited-first`, `source-order`.

### Reply_EdgeSource

Graph edge provider, independent of article search providers.

Values: `icite`, `semantic-scholar`.

</details>

## Next

[`biomcp article citations`](/reference/commands/article-citations/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
