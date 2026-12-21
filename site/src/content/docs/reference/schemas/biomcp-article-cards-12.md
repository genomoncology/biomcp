---
title: Reply of biomcp get article (biomcp.article-cards/12)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get article: the
  fields of schema biomcp.article-cards/12."
goal: "Parse the biomcp.article-cards/12 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.article-cards/12
kind: reference
verified: 2026-12-17
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get article`](/reference/commands/get-article/) and [`biomcp article text`](/reference/commands/article-text/) reply with `schema` set to `biomcp.article-cards/12`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.article-cards/12` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ArticleCards](#reply_articlecards). `query` holds [Reply_ArticleGet](#reply_articleget). `query` repeats the request as BioMCP read it.

### Reply_ArticleCards

Cards in caller order.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ArticleCardItem](#reply_articlecarditem) | Per-input answers. Optional. |

### Reply_ArticleGet

Get one to twenty article inputs in caller order.

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | list of [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | PubMed IDs, PMC IDs, DOIs or Europe PMC preprint IDs, in input order. |
| `section` | list of [Reply_ArticleSectionWord](#reply_articlesectionword) | Requested [section words](/concepts/progressive-disclosure/); trailing words and --section share this field. Optional. |

### Other types in this reply

36 more types appear only in this reply: [Reply_AbstractPart](#reply_abstractpart), [Reply_Affiliation](#reply_affiliation), [Reply_AnnotatedEntity](#reply_annotatedentity), [Reply_AnnotationKind](#reply_annotationkind), [Reply_Article](#reply_article), [Reply_ArticleBodyPartKind](#reply_articlebodypartkind), [Reply_ArticleCardItem](#reply_articlecarditem), [Reply_ArticleIndexing](#reply_articleindexing), [Reply_ArticleMatch](#reply_articlematch), [Reply_ArticleMatchKind](#reply_articlematchkind), [Reply_ArticleResolution](#reply_articleresolution), [Reply_ArticleSection](#reply_articlesection), [Reply_ArticleSectionWord](#reply_articlesectionword), [Reply_ArticleSections](#reply_articlesections), [Reply_ArticleTldr](#reply_articletldr), [Reply_Capped_Affiliation](#reply_capped_affiliation), [Reply_Capped_AnnotatedEntity](#reply_capped_annotatedentity), [Reply_FigureCaption](#reply_figurecaption), [Reply_FullText](#reply_fulltext), [Reply_MeshHeading](#reply_meshheading), [Reply_MeshQualifier](#reply_meshqualifier), [Reply_PdfLink](#reply_pdflink), [Reply_PublicationRelation](#reply_publicationrelation), [Reply_PublicationRelationDirection](#reply_publicationrelationdirection), [Reply_PublicationRelationKind](#reply_publicationrelationkind), [Reply_Section_ArticleCitationCounts](#reply_section_articlecitationcounts), [Reply_Section_ArticleIndexing](#reply_section_articleindexing), [Reply_Section_ArticleTldr](#reply_section_articletldr), [Reply_Section_Capped_AnnotatedEntity](#reply_section_capped_annotatedentity), [Reply_Section_FullText](#reply_section_fulltext), [Reply_Section_PdfLink](#reply_section_pdflink), [Reply_Section_Supplements](#reply_section_supplements), [Reply_SupplementFile](#reply_supplementfile), [Reply_SupplementFileKind](#reply_supplementfilekind), [Reply_Supplements](#reply_supplements), [Reply_TextPart](#reply_textpart). Open the list below to read their fields.

<details>
<summary>Fields of the 36 other types</summary>

### Reply_AbstractPart

One source-labelled abstract paragraph.

| Field | Type | Meaning |
| --- | --- | --- |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Heading that identifies the abstract section, such as Methods or Results. Optional. |
| `text` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) | Whole paragraph text. |

### Reply_Affiliation

An institution an author lists as an affiliation, as the citation record writes it.

Type: string.

### Reply_AnnotatedEntity

One normalized concept a text-mining service found in an article, with its mention count.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint64) | Number of mentions of the concept in the article. |
| `entrez_id` | [Reply_NcbiGeneId](/reference/schemas/types/#reply_ncbigeneid) or null | NCBI Gene identity of a gene, or of the gene a variant lies in. Optional. |
| `hgvs` | [Reply_Text](/reference/schemas/types/#reply_text) or null | HGVS expression of a variant, as the service writes it. Optional. |
| `identifier` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The service's identifier for a species or cell line. Optional. |
| `kind` | [Reply_AnnotationKind](#reply_annotationkind) | Category of the concept. |
| `mesh` | [Reply_Text](/reference/schemas/types/#reply_text) or null | MeSH identifier of a disease or chemical, as the service spells it. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The service's normalized name for the concept. Optional. |
| `rsid` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Reference SNP identifier of a variant, as the service writes it. Optional. |

### Reply_AnnotationKind

Category of a concept a text-mining service found in an article, in a fixed tie order.

Type: string.

### Reply_Article

Publication content and the result of applying text access terms.

| Field | Type | Meaning |
| --- | --- | --- |
| `abstract_parts` | list of [Reply_AbstractPart](#reply_abstractpart) | Whole abstract, preserving labels and source order. Optional. |
| `authors` | [Reply_Capped_Text](/reference/schemas/types/#reply_capped_text) | Authors in source order. |
| `book_title` | [Reply_Text](/reference/schemas/types/#reply_text) | Title of the containing book for a PubMed chapter. Optional. |
| `bookshelf_url` | [Reply_Text](/reference/schemas/types/#reply_text) | The NCBI Bookshelf chapter identified by the PubMed book accession. Optional. |
| `corrections` | list of [Reply_PublicationRelation](#reply_publicationrelation) | Publisher-stated relationships to other publications. Optional. |
| `date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Publication date at source precision. Optional. |
| `doi` | [Reply_Doi](/reference/schemas/types/#reply_doi) | Digital Object Identifier assigned to the publication, when available. Optional. |
| `electronic_date` | [Reply_PublisherDate](/reference/schemas/types/#reply_publisherdate) or null | Electronic publication date when different from the publication date. Optional. |
| `europepmc_id` | [Reply_EuropePmcId](/reference/schemas/types/#reply_europepmcid) | Checked Europe PMC identifier when supplied. Optional. |
| `journal` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Name of the journal in which the article was published. Optional. |
| `pmcid` | [Reply_Pmcid](/reference/schemas/types/#reply_pmcid) | Checked PMC identifier when supplied. Optional. |
| `pmid` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) | Checked PubMed identifier when supplied. Optional. |
| `semantic_scholar_id` | [Reply_SemanticScholarId](/reference/schemas/types/#reply_semanticscholarid) | Checked Semantic Scholar paper identifier when supplied. Optional. |
| `text_withheld` | [Reply_WithheldArticleText](/reference/schemas/types/#reply_withheldarticletext) or null | Text access notice for this reply. Optional. |
| `title` | [Reply_Text](/reference/schemas/types/#reply_text) | Whole title with inline text preserved. Optional. |
| `types` | list of [Reply_PublicationType](/reference/schemas/types/#reply_publicationtype) | Publication categories supplied by the source. Optional. |
| `unlisted_types` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Publication categories outside the listed types, kept as the source wrote them. Optional. |

### Reply_ArticleBodyPartKind

Whether a part of an article's body is one of its sections or one of its tables.

Type: string.

### Reply_ArticleCardItem

Answer to one input; shared DOIs may expand to several consecutive items.

| Field | Type | Meaning |
| --- | --- | --- |
| `abstract_truncated` | string or null | Present when the card shows only an abstract excerpt. Directs the reader to the full source. Optional. |
| `answer` | [Reply_ArticleResolution](#reply_articleresolution) or null | Absent only when a provider failed. Optional. |
| `input` | [Reply_ArticleInput](/reference/schemas/types/#reply_articleinput) | Original selector. |
| `more` | list of [Reply_ArticleSection](#reply_articlesection) | Applicable sections omitted by this request. Optional. |
| `sections` | [Reply_ArticleSections](#reply_articlesections) or null | Requested section states for a resolved card. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This card's outcome. |

### Reply_ArticleIndexing

Index terms and author identities a citation record supplies for one article.

| Field | Type | Meaning |
| --- | --- | --- |
| `affiliations` | [Reply_Capped_Affiliation](#reply_capped_affiliation) | Author affiliations in source order. |
| `keywords` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Author keywords in source order. Optional. |
| `mesh` | list of [Reply_MeshHeading](#reply_meshheading) | MeSH headings in source order. Optional. |
| `orcids` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Author ORCID identifiers, as the source spells them. Optional. |

### Reply_ArticleMatch

Identity evidence for an article card.

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | [Reply_ArticleMatchKind](#reply_articlematchkind) | Namespace used to resolve the card. |

### Reply_ArticleMatchKind

Identifier used to resolve this article.

Type: string.

### Reply_ArticleResolution

Result of resolving an article selector.

One of these forms:

- `resolution` is `"resolved"`: A record whose own identity agrees with the input. Fields: `card` ([Reply_Article](#reply_article)), `fetched` (integer or null, optional), `match` ([Reply_ArticleMatch](#reply_articlematch)).
- `resolution` is `"not-found"`: The source confirmed no matching record.

### Reply_ArticleSection

A landed article section.

Type: string.

### Reply_ArticleSectionWord

Article section request including all landed sections.

Type: string.

### Reply_ArticleSections

Landed article sections with independent source states.

| Field | Type | Meaning |
| --- | --- | --- |
| `annotations` | [Reply_Section_Capped_AnnotatedEntity](#reply_section_capped_annotatedentity) or null | Normalized PubTator3 entities. Optional. |
| `citations` | [Reply_Section_ArticleCitationCounts](#reply_section_articlecitationcounts) or null | Citation counts from NIH iCite. Optional. |
| `fulltext` | [Reply_Section_FullText](#reply_section_fulltext) or null | Licensed PMC body outline; license_terms says what the license allows. Optional. |
| `indexing` | [Reply_Section_ArticleIndexing](#reply_section_articleindexing) or null | Index terms from the card's own EFetch citation. Optional. |
| `pdf` | [Reply_Section_PdfLink](#reply_section_pdflink) or null | Publisher PDF link; no file is downloaded. Optional. |
| `supplements` | [Reply_Section_Supplements](#reply_section_supplements) or null | JATS supplementary files confirmed by the bucket record. Optional. |
| `tldr` | [Reply_Section_ArticleTldr](#reply_section_articletldr) or null | Machine-written Semantic Scholar summary. Optional. |

### Reply_ArticleTldr

A machine-written one-sentence summary of a paper, with the provider's citation counts.

| Field | Type | Meaning |
| --- | --- | --- |
| `cited_by` | integer or null | Papers the provider counts as citing this one. Optional. |
| `influential_cited_by` | integer or null | Citing papers the provider marks as influential. Optional. |
| `machine_written` | boolean | True: the summary is generated prose, not the authors' words. |
| `model` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Version of the model that wrote the summary, as the provider names it. Optional. |
| `text` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The provider's complete one-sentence summary. Optional. |

### Reply_Capped_Affiliation

A list cut to a maximum length. `total` counts the items before the cut.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_Affiliation](#reply_affiliation) | The items, in the source's order. Optional. |
| `total` | integer (uint64) | How many distinct items there were before the cut. |

### Reply_Capped_AnnotatedEntity

A list cut to a maximum length. `total` counts the items before the cut.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_AnnotatedEntity](#reply_annotatedentity) | The items, in the source's order. Optional. |
| `total` | integer (uint64) | How many distinct items there were before the cut. |

### Reply_FigureCaption

A figure's label and caption, in document order.

| Field | Type | Meaning |
| --- | --- | --- |
| `caption` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) | The figure's caption. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The figure's label, such as "Figure 1". Optional. |

### Reply_FullText

Bucket license and body outline; processing version is not publication chronology.

| Field | Type | Meaning |
| --- | --- | --- |
| `figures` | list of [Reply_FigureCaption](#reply_figurecaption) | Source figure captions in document order. Optional. |
| `license` | [Reply_License](/reference/schemas/types/#reply_license) | Selected bucket license. |
| `license_terms` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What `license` allows, in plain words from the Creative Commons deed or PMC's Copyright Notice. Optional. |
| `manuscript` | boolean or null | Whether the record holds the author's accepted manuscript. Optional. |
| `parts` | list of [Reply_TextPart](#reply_textpart) | Bounded body parts in reading order. Optional. |
| `processing_version` | integer or null | The record's processing version, which orders PMC's reprocessing and is not a<br />publication date. Optional. |

### Reply_MeshHeading

A MeSH descriptor and its qualifiers retain their independent major-topic flags.

| Field | Type | Meaning |
| --- | --- | --- |
| `descriptor` | [Reply_Text](/reference/schemas/types/#reply_text) | Medical Subject Headings term assigned to the article. |
| `major` | boolean | Descriptor major-topic flag. |
| `qualifiers` | list of [Reply_MeshQualifier](#reply_meshqualifier) | Subheadings that narrow the meaning of the assigned MeSH term. Optional. |

### Reply_MeshQualifier

A qualifier attached to a MeSH descriptor.

| Field | Type | Meaning |
| --- | --- | --- |
| `major` | boolean | Qualifier major-topic flag. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Source qualifier. |

### Reply_PdfLink

Semantic Scholar's paper access record with what its license allows. Reading this section never downloads the file.

| Field | Type | Meaning |
| --- | --- | --- |
| `disclaimer` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Text describing caveats on the PDF or its availability. Optional. |
| `license` | [Reply_Text](/reference/schemas/types/#reply_text) or null | License label supplied for the PDF. Optional. |
| `license_terms` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What `recognized_license` allows, in plain words from its Creative Commons deed; when none is recognized, that free to read is not free to reuse. Optional. |
| `recognized_license` | [Reply_License](/reference/schemas/types/#reply_license) or null | The license BioMCP recognizes in `license`; absent when the label is missing or one it<br />does not recognize, which grants no reuse rights. Optional. |
| `status` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Access category for the PDF as recorded by Semantic Scholar. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Web address for the paper's PDF. Optional. |

### Reply_PublicationRelation

One publisher-stated relationship to another publication.

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | [Reply_PublicationRelationKind](#reply_publicationrelationkind) | Correction category. |
| `pmid` | [Reply_Pmid](/reference/schemas/types/#reply_pmid) | Related PMID, when supplied. Optional. |
| `raw_relation` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher’s relationship term. Optional. |
| `relation` | [Reply_PublicationRelationDirection](#reply_publicationrelationdirection) | Whether the related record is a notice or original. |

### Reply_PublicationRelationDirection

Direction of a source correction relationship.

Type: string.

### Reply_PublicationRelationKind

Source correction relationship kind.

Type: string.

### Reply_Section_ArticleCitationCounts

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ArticleCitationCounts](/reference/schemas/types/#reply_articlecitationcounts)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ArticleIndexing

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ArticleIndexing](#reply_articleindexing)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ArticleTldr

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ArticleTldr](#reply_articletldr)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_Capped_AnnotatedEntity

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_Capped_AnnotatedEntity](#reply_capped_annotatedentity)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_FullText

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_FullText](#reply_fulltext)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_PdfLink

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_PdfLink](#reply_pdflink)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_Supplements

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_Supplements](#reply_supplements)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_SupplementFile

A supplementary file an article declares and its archive holds.

| Field | Type | Meaning |
| --- | --- | --- |
| `caption` | [Reply_Markdown](/reference/schemas/types/#reply_markdown) or null | The file's caption, when the article gives one. Optional. |
| `kind` | [Reply_SupplementFileKind](#reply_supplementfilekind) | The file's format. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The file's label, when the article gives one. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact file name in the archive. |
| `url` | [Reply_SupplementUrl](/reference/schemas/types/#reply_supplementurl) or null | The file's address as the archive's file list gives it, when a reader matched the<br />file to that list; it is not fetched to state it. Optional. |

### Reply_SupplementFileKind

Format of a supplementary file, from its declared media type or else its file suffix.

Type: string.

### Reply_Supplements

Available supplements with their owning article license.

| Field | Type | Meaning |
| --- | --- | --- |
| `files` | list of [Reply_SupplementFile](#reply_supplementfile) | Exact JATS/record intersection. Optional. |
| `license` | [Reply_License](/reference/schemas/types/#reply_license) | Article license from the record. |
| `license_terms` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What `license` allows, in plain words from the Creative Commons deed or PMC's Copyright Notice. Optional. |

### Reply_TextPart

One independently readable bounded part.

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | [Reply_ArticleBodyPartKind](#reply_articlebodypartkind) | Whether the part is a section or a table. |
| `number` | integer (uint32) | One-based reader selector. |
| `title` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The section's title or the table's label, as the article writes it. Optional. |
| `tokens` | integer (uint32) | Compact serialized text bytes divided by four, rounded up. |

</details>

## Next

[`biomcp get article`](/reference/commands/get-article/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.
