---
title: Entities and sections
head:
  - tag: title
    content: BioMCP record types and their sections
description: Every kind of record BioMCP can search or read, such as gene,
  variant, drug and trial, with the sections you can ask for.
goal: Find which commands and sections each BioMCP entity has.
reader: A BioMCP user or agent choosing a command
kind: reference
verified: 2026-12-21
---

BioMCP groups commands by [entity](/concepts/progressive-disclosure/#entities), the kind of record they read. Each row lists the entity's commands and the [section words](/concepts/progressive-disclosure/#sections-disclose-more) its `get` command accepts.

| Entity | Commands | Sections of get |
| --- | --- | --- |
| biomarker | [search biomarker](/reference/commands/search-biomarker/)<br/>[get biomarker](/reference/commands/get-biomarker/) |  |
| author | [author papers](/reference/commands/author-papers/)<br/>[search author](/reference/commands/search-author/)<br/>[get author](/reference/commands/get-author/)<br/>[author](/reference/commands/author/) |  |
| organization | [search organization](/reference/commands/search-organization/) |  |
| cell-line | [cell-line assay-count](/reference/commands/cell-line-assay-count/)<br/>[search cell-line](/reference/commands/search-cell-line/)<br/>[get cell-line](/reference/commands/get-cell-line/)<br/>[cell-line](/reference/commands/cell-line/) | `names` `identity` `xrefs` `variants` `chembl` `all` |
| gwas | [get gwas](/reference/commands/get-gwas/)<br/>[search gwas](/reference/commands/search-gwas/) | `loci` `associations` `ancestries` |
| protein | [protein features](/reference/commands/protein-features/)<br/>[protein isoforms](/reference/commands/protein-isoforms/)<br/>[protein domains](/reference/commands/protein-domains/)<br/>[protein complexes](/reference/commands/protein-complexes/)<br/>[protein complex-members](/reference/commands/protein-complex-members/)<br/>[protein structures](/reference/commands/protein-structures/)<br/>[protein sequence](/reference/commands/protein-sequence/)<br/>[search protein](/reference/commands/search-protein/)<br/>[get protein](/reference/commands/get-protein/)<br/>[protein](/reference/commands/protein/) | `features` `domains` `isoforms` `complexes` `interactions` `chembl` `structures` `function` `diseases` `sequence` `all` |
| phenotype | [search phenotype](/reference/commands/search-phenotype/)<br/>[get phenotype](/reference/commands/get-phenotype/) | `synonyms` `xrefs` `hierarchy` `diseases` `genes` `ancestors` |
| pathway | [search pathway](/reference/commands/search-pathway/)<br/>[get pathway](/reference/commands/get-pathway/)<br/>[pathway genes](/reference/commands/pathway-genes/)<br/>[pathway events](/reference/commands/pathway-events/)<br/>[pathway](/reference/commands/pathway/) | `summary` `genes` `events` `all` |
| study | [search study](/reference/commands/search-study/)<br/>[get study](/reference/commands/get-study/) | `profiles` `sample-lists` `mutations` `structural-variants` `samples` `cna` `files` `all` |
| pgx | [search pgx](/reference/commands/search-pgx/)<br/>[get pgx](/reference/commands/get-pgx/) | `recommendations` `guidelines` `diplotype` `annotations` |
| diagnostic | [search diagnostic](/reference/commands/search-diagnostic/)<br/>[get diagnostic](/reference/commands/get-diagnostic/) | `genes` `conditions` `methods` `summary` `regulatory` `supplements` |
| adverse-event | [search adverse-event](/reference/commands/search-adverse-event/)<br/>[get adverse-event](/reference/commands/get-adverse-event/) | `drugs` `reactions` `unii` `rxcui` `product-ndc` `package-ndc` `spl-id` `spl-set-id` `application-number` `devices` `narrative` |
| disease | [search disease](/reference/commands/search-disease/)<br/>[get disease](/reference/commands/get-disease/) | `synonyms` `xrefs` `hierarchy` `genes` `phenotypes` `incidence` `survival` `prevalence` `gene-validity` |
| drug | [search drug](/reference/commands/search-drug/)<br/>[get drug](/reference/commands/get-drug/) | `xrefs` `targets` `indications` `civic` `label` `approvals` `label-history` `regulatory` `interactions` `markets` `essential-medicines` |
| gene | [get gene](/reference/commands/get-gene/)<br/>[search gene](/reference/commands/search-gene/) | `protein` `civic` `clingen` `gencc` `clinvar` `constraint` `expression` `pathways` `oncokb` `all` |
| article | [search article](/reference/commands/search-article/)<br/>[get article](/reference/commands/get-article/)<br/>[article supplement](/reference/commands/article-supplement/)<br/>[article pdf](/reference/commands/article-pdf/)<br/>[article text](/reference/commands/article-text/)<br/>[article citations](/reference/commands/article-citations/)<br/>[article references](/reference/commands/article-references/)<br/>[article citation-evidence](/reference/commands/article-citation-evidence/)<br/>[article recommendations](/reference/commands/article-recommendations/)<br/>[article](/reference/commands/article/) | `annotations` `fulltext` `supplements` `tldr` `citations` `indexing` `pdf` `all` |
| trial | [search trial](/reference/commands/search-trial/)<br/>[get trial](/reference/commands/get-trial/)<br/>[trial document](/reference/commands/trial-document/)<br/>[trial](/reference/commands/trial/) | `eligibility` `outcomes` `results` `flow` `baseline` `arms` `locations` `contacts` `references` `documents` `all` `diseases` `summary` |
| variant | [variant assertions](/reference/commands/variant-assertions/)<br/>[get variant](/reference/commands/get-variant/)<br/>[variant population](/reference/commands/variant-population/)<br/>[search variant](/reference/commands/search-variant/)<br/>[variant recurrence](/reference/commands/variant-recurrence/)<br/>[variant normalize](/reference/commands/variant-normalize/)<br/>[variant](/reference/commands/variant/) | `clinvar` `erepo` `population` `gwas` `civic` `alphagenome` `oncokb` `hotspots` `predict` `conservation` `cosmic` `all` |
| grant | [search grant](/reference/commands/search-grant/) |  |

## Links between records

To move from one kind of record to another, read a section with `get` or add an option to `search`. A link repeats what the source says; it does not decide what the link means clinically.

| From | To |
| --- | --- |
| adverse-event | drug: `get adverse-event` section `drugs` |
| author | article: `search article --author` |
| biomarker | diagnostic: `search diagnostic --biomarker` |
| cell-line | variant: `get cell-line` section `variants` |
| diagnostic | gene: `get diagnostic` section `genes` |
| disease | article: `search article --disease`<br/>cell-line: `search cell-line --disease`<br/>gene: `get disease` section `genes`<br/>phenotype: `get disease` section `phenotypes` |
| drug | adverse-event: `search adverse-event --drug`<br/>article: `search article --drug`<br/>pgx: `search pgx --drug` |
| gene | article: `search article --gene`<br/>cell-line: `search cell-line --gene`<br/>diagnostic: `search diagnostic --gene`<br/>diagnostic: `search diagnostic --gene-id`<br/>gwas: `search gwas --gene`<br/>pathway: `get gene` section `pathways`<br/>pathway: `search pathway --gene`<br/>pgx: `search pgx --gene`<br/>protein: `get gene` section `protein`<br/>protein: `search protein --gene`<br/>trial: `search trial --gene`<br/>variant: `search variant --gene` |
| pathway | gene: `get pathway` section `genes` |
| phenotype | disease: `get phenotype` section `diseases`<br/>disease: `search disease --phenotype`<br/>gene: `get phenotype` section `genes` |
| protein | cell-line: `search cell-line --protein`<br/>disease: `get protein` section `diseases`<br/>variant: `search variant --protein` |
| study | gwas: `search gwas --study` |
| trial | disease: `get trial` section `diseases` |
| variant | article: `search article --variant`<br/>gwas: `get variant` section `gwas`<br/>gwas: `search gwas --variant`<br/>pgx: `search pgx --variant`<br/>trial: `search trial --variant` |
