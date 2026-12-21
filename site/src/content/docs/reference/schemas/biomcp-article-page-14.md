---
title: Reply of biomcp search article (biomcp.article-page/14)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search article: the
  fields of schema biomcp.article-page/14."
goal: "Parse the biomcp.article-page/14 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.article-page/14
kind: reference
verified: 2026-12-16
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search article`](/reference/commands/search-article/) replies with `schema` set to `biomcp.article-page/14`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.article-page/14` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ArticlePage](#reply_articlepage). `query` holds [Reply_ArticleSearch](#reply_articlesearch). `query` repeats the request as BioMCP read it.

### Reply_ArticlePage

A slice of the stored article source order.

| Field | Type | Meaning |
| --- | --- | --- |
| `candidates` | list of [Reply_LitVarCandidate](#reply_litvarcandidate) | Nearby source candidates when an exact variant was not uniquely selected. Optional. |
| `items` | list of [Reply_ArticleSearchRow](#reply_articlesearchrow) | Original ordered items. Optional. |

### Reply_ArticleSearch

Checked search selectors and [pool](/concepts/glossary/#pool) cursor.

| Field | Type | Meaning |
| --- | --- | --- |
| `affiliation` | [Reply_Text](/reference/schemas/types/#reply_text) | PubMed/Europe PMC affiliation words.<br />PubMed and Europe PMC only: author affiliation words, such as an institution, sent to the source's affiliation field as one phrase. Optional. |
| `author` | [Reply_Text](/reference/schemas/types/#reply_text) | PubMed/Europe PMC author words.<br />PubMed and Europe PMC only: author words sent to the source's author field. Optional. |
| `disease` | [Reply_Text](/reference/schemas/types/#reply_text) | Disease words.<br />Available for command sources except LitVar. Optional. |
| `drug` | [Reply_Text](/reference/schemas/types/#reply_text) | Drug words.<br />Available for command sources except LitVar. Optional. |
| `exact_term` | boolean | Search the typed drug term without resolving its other names. Optional. |
| `gene` | [Reply_GeneInput](/reference/schemas/types/#reply_geneinput) | Gene symbol or ID.<br />Gene input; PubMed resolves it through HGNC. Optional. |
| `journal` | [Reply_Text](/reference/schemas/types/#reply_text) | PubMed/Europe PMC journal words.<br />PubMed and Europe PMC only: journal words sent to the source's journal field. Optional. |
| `license_lookup` | boolean | Read licences from Europe PMC.<br />Also ask Europe PMC for each row's licence and open-access flag; slow, often several seconds. Optional. |
| `limit` | integer (uint32) | Maximum page length. Optional. |
| `no_access_lookup` | boolean | Skip the open-access lookup.<br />Do not ask NCBI which rows are in PubMed Central's open-access subset. Optional. |
| `no_preprints` | boolean | Exclude preprints.<br />PubMed and Europe PMC only: exclude preprints using the source's own filter. Optional. |
| `offset` | integer (uint32) | Number of pool items to skip. Optional. |
| `open_access` | boolean | [Native](/concepts/glossary/#native) open access.<br />PubMed, Europe PMC and Semantic Scholar only: require native open access; Semantic Scholar means a public PDF. Optional. |
| `pool` | [Reply_Text](/reference/schemas/types/#reply_text) | Stable result snapshot.<br />Stable snapshot from an earlier response. Optional. |
| `retracted` | [Reply_RetractionFilter](#reply_retractionfilter) | Retraction filter.<br />Include retracted papers by default. Exclusion is supported only by PubMed and Europe PMC. Optional. |
| `since` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) | First publication date.<br />PubMed, Europe PMC and Semantic Scholar only: inclusive lower publication-date bound; PubMed matches electronic or print date. Optional. |
| `sort` | [Reply_ArticleSort](#reply_articlesort) | rank, date or citations.<br />rank (default): native provider order; several sources take turns; native search cost.<br />date: native search cost; PubMed means date added and Europe PMC means newest first; other sources refuse it.<br />citations: most cited first across the whole pool; adds iCite calls, about 1 s per 1,000 PMIDs.<br />All sources support citations. Optional. |
| `source` | list of [Reply_ArticleSource](#reply_articlesource) | Sources; default pubmed.<br />Sources to search in caller order, comma separated. Default: pubmed.<br />Several sources take turns, remove duplicates and show every native rank.<br />pubmed: keywords with PubMed MeSH mapping; dropped words appear as notices.<br />europepmc: words in open full text and preprints; incidental mentions are possible.<br />litvar: exact variant publications; requires --variant and a protein change needs --gene; unresolved inputs return candidates.<br />semantic-scholar: broad discovery; a shared keyless pool may return 429; an optional free key raises the limit.<br />litsense: sentence resemblance on plain unquoted phrases (30% word overlap, not exact match; unrelated hits and timeouts are possible).<br />pubtator: entity and word search including full text; needs the right entity ID; --gene uses HGNC Entrez identity and cannot run without that join. Optional. |
| `text` | [Reply_Text](/reference/schemas/types/#reply_text) | Source search words.<br />Words sent to each named source in its default fields; unsupported by LitVar, which requires a variant selector. Optional. |
| `type` | [Reply_ArticleType](#reply_articletype) | Publication type.<br />PubMed and Europe PMC only: native publication-type filter. Optional. |
| `until` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) | Last publication date.<br />PubMed, Europe PMC and Semantic Scholar only: inclusive upper publication-date bound; PubMed matches electronic or print date. Optional. |
| `variant` | [Reply_Text](/reference/schemas/types/#reply_text) | Variant words. Optional. |

### Other types in this reply

6 more types appear only in this reply: [Reply_ArticleSearchRow](#reply_articlesearchrow), [Reply_ArticleSort](#reply_articlesort), [Reply_ArticleSource](#reply_articlesource), [Reply_ArticleType](#reply_articletype), [Reply_LitVarCandidate](#reply_litvarcandidate), [Reply_RetractionFilter](#reply_retractionfilter). Open the list below to read their fields.

<details>
<summary>Fields of the 6 other types</summary>

### Reply_ArticleSearchRow

One search result in source order, including a summary hole; iCite counts only under citation ordering.

| Field | Type | Meaning |
| --- | --- | --- |
| `counts` | [Reply_ArticleCitationCounts](/reference/schemas/types/#reply_articlecitationcounts) or null | iCite's counts for the paper, only under citation ordering. Optional. |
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

### Reply_ArticleSort

Article ordering supported by this command.

Values: `rank`, `date`, `citations`.

### Reply_ArticleSource

Source selectors supported by article search.

Values: `pubmed`, `europepmc`, `litvar`, `semantic-scholar`, `litsense`, `pubtator`.

### Reply_ArticleType

Publication-type selectors sent to the named sources.

Values: `trial`, `randomized`, `review`, `systematic-review`, `meta-analysis`, `guideline`, `case-report`.

### Reply_LitVarCandidate

A variant a literature service offers for a search term, without a clinical ranking.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer or null | Number of publications the service links to the variant. Optional. |
| `gene` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Gene symbols the service links to the variant. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The service's name for the variant. Optional. |
| `rsid` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Reference SNP identifier the service links to the variant. Optional. |

### Reply_RetractionFilter

Native retraction inclusion policy.

Values: `include`, `exclude`.

</details>

## Next

[`biomcp search article`](/reference/commands/search-article/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
