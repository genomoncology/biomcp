---
title: Reply schemas
description: Every reply schema in BioMCP 1.0.0, with the commands that return it.
goal: Find the JSON schema of a BioMCP reply and the commands that return it.
reader: A developer or agent parsing BioMCP JSON
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. Its `schema` field names the reply schema, such as `biomcp.gene-cards/16`, so code that parses replies can pick the right fields. Each schema below has a page with its fields. The fields every reply shares are on [reply envelope and shared types](/reference/schemas/types/). `biomcp schema ID` prints one schema as JSON Schema.

| Schema | Returned by |
| --- | --- |
| [`biomcp.adverse-event-devices/8`](/reference/schemas/biomcp-adverse-event-devices-8/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-drugs/8`](/reference/schemas/biomcp-adverse-event-drugs-8/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-faers-card/9`](/reference/schemas/biomcp-adverse-event-faers-card-9/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-identifiers/6`](/reference/schemas/biomcp-adverse-event-identifiers-6/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-maude-card/8`](/reference/schemas/biomcp-adverse-event-maude-card-8/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-narrative/7`](/reference/schemas/biomcp-adverse-event-narrative-7/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.adverse-event-page/9`](/reference/schemas/biomcp-adverse-event-page-9/) | [`search adverse-event`](/reference/commands/search-adverse-event/) |
| [`biomcp.adverse-event-reactions/8`](/reference/schemas/biomcp-adverse-event-reactions-8/) | [`get adverse-event`](/reference/commands/get-adverse-event/) |
| [`biomcp.article-cards/12`](/reference/schemas/biomcp-article-cards-12/) | [`get article`](/reference/commands/get-article/), [`article text`](/reference/commands/article-text/) |
| [`biomcp.article-edges/15`](/reference/schemas/biomcp-article-edges-15/) | [`article citations`](/reference/commands/article-citations/), [`article references`](/reference/commands/article-references/) |
| [`biomcp.article-evidence/8`](/reference/schemas/biomcp-article-evidence-8/) | [`article citation-evidence`](/reference/commands/article-citation-evidence/) |
| [`biomcp.article-page/14`](/reference/schemas/biomcp-article-page-14/) | [`search article`](/reference/commands/search-article/) |
| [`biomcp.article-pdf/8`](/reference/schemas/biomcp-article-pdf-8/) | [`article pdf`](/reference/commands/article-pdf/) |
| [`biomcp.article-recommendations/14`](/reference/schemas/biomcp-article-recommendations-14/) | [`article recommendations`](/reference/commands/article-recommendations/) |
| [`biomcp.article-supplement/9`](/reference/schemas/biomcp-article-supplement-9/) | [`article supplement`](/reference/commands/article-supplement/) |
| [`biomcp.article-text/10`](/reference/schemas/biomcp-article-text-10/) | [`article text`](/reference/commands/article-text/) |
| [`biomcp.author-card/8`](/reference/schemas/biomcp-author-card-8/) | [`get author`](/reference/commands/get-author/) |
| [`biomcp.author-page/7`](/reference/schemas/biomcp-author-page-7/) | [`search author`](/reference/commands/search-author/) |
| [`biomcp.author-paper-details/8`](/reference/schemas/biomcp-author-paper-details-8/) | [`author papers`](/reference/commands/author-papers/) |
| [`biomcp.author-papers/7`](/reference/schemas/biomcp-author-papers-7/) | [`author papers`](/reference/commands/author-papers/) |
| [`biomcp.biomarker-page/6`](/reference/schemas/biomcp-biomarker-page-6/) | [`search biomarker`](/reference/commands/search-biomarker/) |
| [`biomcp.biomarker-result/6`](/reference/schemas/biomcp-biomarker-result-6/) | [`get biomarker`](/reference/commands/get-biomarker/) |
| [`biomcp.cell-line-assay-count/8`](/reference/schemas/biomcp-cell-line-assay-count-8/) | [`cell-line assay-count`](/reference/commands/cell-line-assay-count/) |
| [`biomcp.cell-line-card/11`](/reference/schemas/biomcp-cell-line-card-11/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.cell-line-chembl/9`](/reference/schemas/biomcp-cell-line-chembl-9/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.cell-line-filtered-page/4`](/reference/schemas/biomcp-cell-line-filtered-page-4/) | [`search cell-line`](/reference/commands/search-cell-line/) |
| [`biomcp.cell-line-identity/8`](/reference/schemas/biomcp-cell-line-identity-8/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.cell-line-names/7`](/reference/schemas/biomcp-cell-line-names-7/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.cell-line-page/10`](/reference/schemas/biomcp-cell-line-page-10/) | [`search cell-line`](/reference/commands/search-cell-line/) |
| [`biomcp.cell-line-variants/9`](/reference/schemas/biomcp-cell-line-variants-9/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.cell-line-xrefs/8`](/reference/schemas/biomcp-cell-line-xrefs-8/) | [`get cell-line`](/reference/commands/get-cell-line/) |
| [`biomcp.diagnostic-card/6`](/reference/schemas/biomcp-diagnostic-card-6/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-companion/7`](/reference/schemas/biomcp-diagnostic-companion-7/) | [`search diagnostic`](/reference/commands/search-diagnostic/) |
| [`biomcp.diagnostic-conditions/7`](/reference/schemas/biomcp-diagnostic-conditions-7/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-genes/7`](/reference/schemas/biomcp-diagnostic-genes-7/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-methods/5`](/reference/schemas/biomcp-diagnostic-methods-5/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-page/8`](/reference/schemas/biomcp-diagnostic-page-8/) | [`search diagnostic`](/reference/commands/search-diagnostic/) |
| [`biomcp.diagnostic-regulatory/4`](/reference/schemas/biomcp-diagnostic-regulatory-4/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-summary/2`](/reference/schemas/biomcp-diagnostic-summary-2/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.diagnostic-supplements/4`](/reference/schemas/biomcp-diagnostic-supplements-4/) | [`get diagnostic`](/reference/commands/get-diagnostic/) |
| [`biomcp.disease-card/8`](/reference/schemas/biomcp-disease-card-8/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-genes/11`](/reference/schemas/biomcp-disease-genes-11/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-hierarchy/7`](/reference/schemas/biomcp-disease-hierarchy-7/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-hpo-page/1`](/reference/schemas/biomcp-disease-hpo-page-1/) | [`search disease`](/reference/commands/search-disease/), [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-incidence/9`](/reference/schemas/biomcp-disease-incidence-9/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-page/7`](/reference/schemas/biomcp-disease-page-7/) | [`search disease`](/reference/commands/search-disease/), [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-phenotypes/11`](/reference/schemas/biomcp-disease-phenotypes-11/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-prevalence/3`](/reference/schemas/biomcp-disease-prevalence-3/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-sites/7`](/reference/schemas/biomcp-disease-sites-7/) | [`search disease`](/reference/commands/search-disease/), [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-survival/9`](/reference/schemas/biomcp-disease-survival-9/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-synonyms/7`](/reference/schemas/biomcp-disease-synonyms-7/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-validity/1`](/reference/schemas/biomcp-disease-validity-1/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.disease-xrefs/7`](/reference/schemas/biomcp-disease-xrefs-7/) | [`get disease`](/reference/commands/get-disease/) |
| [`biomcp.drug-approvals/10`](/reference/schemas/biomcp-drug-approvals-10/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-batch/1`](/reference/schemas/biomcp-drug-batch-1/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-card/9`](/reference/schemas/biomcp-drug-card-9/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-civic/15`](/reference/schemas/biomcp-drug-civic-15/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-crl-card/1`](/reference/schemas/biomcp-drug-crl-card-1/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-crl-page/1`](/reference/schemas/biomcp-drug-crl-page-1/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-essential-medicines/2`](/reference/schemas/biomcp-drug-essential-medicines-2/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-fda-page/9`](/reference/schemas/biomcp-drug-fda-page-9/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-indications/11`](/reference/schemas/biomcp-drug-indications-11/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-interactions/10`](/reference/schemas/biomcp-drug-interactions-10/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-label-history/2`](/reference/schemas/biomcp-drug-label-history-2/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-label/9`](/reference/schemas/biomcp-drug-label-9/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-markets/3`](/reference/schemas/biomcp-drug-markets-3/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-page/9`](/reference/schemas/biomcp-drug-page-9/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-purple-book-page/2`](/reference/schemas/biomcp-drug-purple-book-page-2/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-purple-book-products/2`](/reference/schemas/biomcp-drug-purple-book-products-2/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-recall-card/5`](/reference/schemas/biomcp-drug-recall-card-5/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-recall-page/6`](/reference/schemas/biomcp-drug-recall-page-6/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-regulatory/9`](/reference/schemas/biomcp-drug-regulatory-9/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-safety-communication/2`](/reference/schemas/biomcp-drug-safety-communication-2/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-safety-communications/2`](/reference/schemas/biomcp-drug-safety-communications-2/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-safety-signal-page/1`](/reference/schemas/biomcp-drug-safety-signal-page-1/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-sections/6`](/reference/schemas/biomcp-drug-sections-6/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-targets/10`](/reference/schemas/biomcp-drug-targets-10/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-who-card/5`](/reference/schemas/biomcp-drug-who-card-5/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.drug-who-page/7`](/reference/schemas/biomcp-drug-who-page-7/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-withdrawal-page/1`](/reference/schemas/biomcp-drug-withdrawal-page-1/) | [`search drug`](/reference/commands/search-drug/) |
| [`biomcp.drug-xrefs/7`](/reference/schemas/biomcp-drug-xrefs-7/) | [`get drug`](/reference/commands/get-drug/) |
| [`biomcp.error/5`](/reference/schemas/biomcp-error-5/) | Any command on a usage or local error |
| [`biomcp.gene-cards/16`](/reference/schemas/biomcp-gene-cards-16/) | [`get gene`](/reference/commands/get-gene/) |
| [`biomcp.gene-page/10`](/reference/schemas/biomcp-gene-page-10/) | [`search gene`](/reference/commands/search-gene/) |
| [`biomcp.grant-page/2`](/reference/schemas/biomcp-grant-page-2/) | [`search grant`](/reference/commands/search-grant/) |
| [`biomcp.gwas-ancestries/7`](/reference/schemas/biomcp-gwas-ancestries-7/) | [`get gwas`](/reference/commands/get-gwas/) |
| [`biomcp.gwas-association/8`](/reference/schemas/biomcp-gwas-association-8/) | [`get gwas`](/reference/commands/get-gwas/) |
| [`biomcp.gwas-loci/5`](/reference/schemas/biomcp-gwas-loci-5/) | [`get gwas`](/reference/commands/get-gwas/) |
| [`biomcp.gwas-page/10`](/reference/schemas/biomcp-gwas-page-10/) | [`get gwas`](/reference/commands/get-gwas/), [`search gwas`](/reference/commands/search-gwas/) |
| [`biomcp.gwas-study-page/3`](/reference/schemas/biomcp-gwas-study-page-3/) | [`search gwas`](/reference/commands/search-gwas/) |
| [`biomcp.gwas-study/8`](/reference/schemas/biomcp-gwas-study-8/) | [`get gwas`](/reference/commands/get-gwas/) |
| [`biomcp.health/7`](/reference/schemas/biomcp-health-7/) | [`health`](/reference/commands/health/) |
| [`biomcp.help/7`](/reference/schemas/biomcp-help-7/) | [`help`](/reference/commands/help/), [`help exit`](/reference/commands/help-exit/), [`help search`](/reference/commands/help-search/), [`help search biomarker`](/reference/commands/help-search-biomarker/), [`help search author`](/reference/commands/help-search-author/), [`help search organization`](/reference/commands/help-search-organization/), [`help search cell-line`](/reference/commands/help-search-cell-line/), [`help search gwas`](/reference/commands/help-search-gwas/), [`help search protein`](/reference/commands/help-search-protein/), [`help search phenotype`](/reference/commands/help-search-phenotype/), [`help search pathway`](/reference/commands/help-search-pathway/), [`help search study`](/reference/commands/help-search-study/), [`help search pgx`](/reference/commands/help-search-pgx/), [`help search diagnostic`](/reference/commands/help-search-diagnostic/), [`help search adverse-event`](/reference/commands/help-search-adverse-event/), [`help search disease`](/reference/commands/help-search-disease/), [`help search drug`](/reference/commands/help-search-drug/), [`help search gene`](/reference/commands/help-search-gene/), [`help search article`](/reference/commands/help-search-article/), [`help search trial`](/reference/commands/help-search-trial/), [`help search variant`](/reference/commands/help-search-variant/), [`help search grant`](/reference/commands/help-search-grant/), [`help get`](/reference/commands/help-get/), [`help get biomarker`](/reference/commands/help-get-biomarker/), [`help get author`](/reference/commands/help-get-author/), [`help get cell-line`](/reference/commands/help-get-cell-line/), [`help get gwas`](/reference/commands/help-get-gwas/), [`help get protein`](/reference/commands/help-get-protein/), [`help get phenotype`](/reference/commands/help-get-phenotype/), [`help get pathway`](/reference/commands/help-get-pathway/), [`help get study`](/reference/commands/help-get-study/), [`help get pgx`](/reference/commands/help-get-pgx/), [`help get diagnostic`](/reference/commands/help-get-diagnostic/), [`help get adverse-event`](/reference/commands/help-get-adverse-event/), [`help get disease`](/reference/commands/help-get-disease/), [`help get drug`](/reference/commands/help-get-drug/), [`help get gene`](/reference/commands/help-get-gene/), [`help get article`](/reference/commands/help-get-article/), [`help get trial`](/reference/commands/help-get-trial/), [`help get variant`](/reference/commands/help-get-variant/), [`help get clingen`](/reference/commands/help-get-clingen/), [`help author`](/reference/commands/help-author/), [`help author papers`](/reference/commands/help-author-papers/), [`help cell-line`](/reference/commands/help-cell-line/), [`help cell-line assay-count`](/reference/commands/help-cell-line-assay-count/), [`help protein`](/reference/commands/help-protein/), [`help protein features`](/reference/commands/help-protein-features/), [`help protein isoforms`](/reference/commands/help-protein-isoforms/), [`help protein domains`](/reference/commands/help-protein-domains/), [`help protein complexes`](/reference/commands/help-protein-complexes/), [`help protein complex-members`](/reference/commands/help-protein-complex-members/), [`help protein structures`](/reference/commands/help-protein-structures/), [`help protein sequence`](/reference/commands/help-protein-sequence/), [`help pathway`](/reference/commands/help-pathway/), [`help pathway genes`](/reference/commands/help-pathway-genes/), [`help pathway events`](/reference/commands/help-pathway-events/), [`help article`](/reference/commands/help-article/), [`help article supplement`](/reference/commands/help-article-supplement/), [`help article pdf`](/reference/commands/help-article-pdf/), [`help article text`](/reference/commands/help-article-text/), [`help article citations`](/reference/commands/help-article-citations/), [`help article references`](/reference/commands/help-article-references/), [`help article citation-evidence`](/reference/commands/help-article-citation-evidence/), [`help article recommendations`](/reference/commands/help-article-recommendations/), [`help trial`](/reference/commands/help-trial/), [`help trial document`](/reference/commands/help-trial-document/), [`help variant`](/reference/commands/help-variant/), [`help variant assertions`](/reference/commands/help-variant-assertions/), [`help variant population`](/reference/commands/help-variant-population/), [`help variant recurrence`](/reference/commands/help-variant-recurrence/), [`help variant normalize`](/reference/commands/help-variant-normalize/), [`help sync`](/reference/commands/help-sync/), [`help sync hgnc`](/reference/commands/help-sync-hgnc/), [`help sync clingen`](/reference/commands/help-sync-clingen/), [`help sync gencc`](/reference/commands/help-sync-gencc/), [`help sync wikipathways`](/reference/commands/help-sync-wikipathways/), [`help sync cbioportal-studies`](/reference/commands/help-sync-cbioportal-studies/), [`help sync ema`](/reference/commands/help-sync-ema/), [`help sync ddinter`](/reference/commands/help-sync-ddinter/), [`help sync who-pq`](/reference/commands/help-sync-who-pq/), [`help sync gtr`](/reference/commands/help-sync-gtr/), [`help sync who-ivd`](/reference/commands/help-sync-who-ivd/), [`help sync fda-cdx`](/reference/commands/help-sync-fda-cdx/), [`help sync orphadata`](/reference/commands/help-sync-orphadata/), [`help sync purple-book`](/reference/commands/help-sync-purple-book/), [`help sync gnomad-constraint-v4.0`](/reference/commands/help-sync-gnomad-constraint-v40/), [`help sync gnomad-constraint-v4.1`](/reference/commands/help-sync-gnomad-constraint-v41/), [`help sync fda-safety-signals`](/reference/commands/help-sync-fda-safety-signals/), [`help skill`](/reference/commands/help-skill/), [`help skill list`](/reference/commands/help-skill-list/), [`help skill render`](/reference/commands/help-skill-render/), [`help skill status`](/reference/commands/help-skill-status/), [`help skill install`](/reference/commands/help-skill-install/), [`help source`](/reference/commands/help-source/), [`help source list`](/reference/commands/help-source-list/), [`help version`](/reference/commands/help-version/), [`help mcp-config`](/reference/commands/help-mcp-config/), [`help health`](/reference/commands/help-health/), [`help store`](/reference/commands/help-store/), [`help store clean`](/reference/commands/help-store-clean/), [`help key`](/reference/commands/help-key/), [`help key list`](/reference/commands/help-key-list/), [`help key set`](/reference/commands/help-key-set/), [`help key check`](/reference/commands/help-key-check/), [`help key remove`](/reference/commands/help-key-remove/), [`help serve`](/reference/commands/help-serve/), [`help schema`](/reference/commands/help-schema/), [`help biomarker`](/reference/commands/help-biomarker/), [`help papers`](/reference/commands/help-papers/), [`help organization`](/reference/commands/help-organization/), [`help assay-count`](/reference/commands/help-assay-count/), [`help gwas`](/reference/commands/help-gwas/), [`help features`](/reference/commands/help-features/), [`help isoforms`](/reference/commands/help-isoforms/), [`help domains`](/reference/commands/help-domains/), [`help complexes`](/reference/commands/help-complexes/), [`help complex-members`](/reference/commands/help-complex-members/), [`help structures`](/reference/commands/help-structures/), [`help sequence`](/reference/commands/help-sequence/), [`help phenotype`](/reference/commands/help-phenotype/), [`help genes`](/reference/commands/help-genes/), [`help events`](/reference/commands/help-events/), [`help study`](/reference/commands/help-study/), [`help pgx`](/reference/commands/help-pgx/), [`help diagnostic`](/reference/commands/help-diagnostic/), [`help adverse-event`](/reference/commands/help-adverse-event/), [`help disease`](/reference/commands/help-disease/), [`help drug`](/reference/commands/help-drug/), [`help gene`](/reference/commands/help-gene/), [`help supplement`](/reference/commands/help-supplement/), [`help pdf`](/reference/commands/help-pdf/), [`help text`](/reference/commands/help-text/), [`help citations`](/reference/commands/help-citations/), [`help references`](/reference/commands/help-references/), [`help citation-evidence`](/reference/commands/help-citation-evidence/), [`help recommendations`](/reference/commands/help-recommendations/), [`help document`](/reference/commands/help-document/), [`help assertions`](/reference/commands/help-assertions/), [`help population`](/reference/commands/help-population/), [`help recurrence`](/reference/commands/help-recurrence/), [`help normalize`](/reference/commands/help-normalize/), [`help grant`](/reference/commands/help-grant/), [`help help`](/reference/commands/help-help/), [`help network`](/reference/commands/help-network/), [`help sources`](/reference/commands/help-sources/), [`help config`](/reference/commands/help-config/), [`help questions`](/reference/commands/help-questions/), [`help examples`](/reference/commands/help-examples/), [`help relations`](/reference/commands/help-relations/), [`help network proxy`](/reference/commands/help-network-proxy/), [`help network ca_bundle`](/reference/commands/help-network-ca_bundle/) |
| [`biomcp.key-check/1`](/reference/schemas/biomcp-key-check-1/) | [`key check`](/reference/commands/key-check/) |
| [`biomcp.key/6`](/reference/schemas/biomcp-key-6/) | [`help key ncbi`](/reference/commands/help-key-ncbi/), [`help key semantic-scholar`](/reference/commands/help-key-semantic-scholar/), [`help key orcid`](/reference/commands/help-key-orcid/), [`help key oncokb`](/reference/commands/help-key-oncokb/), [`help key alphagenome`](/reference/commands/help-key-alphagenome/), [`help key nci`](/reference/commands/help-key-nci/), [`help key openfda`](/reference/commands/help-key-openfda/) |
| [`biomcp.nci-trial-cards/15`](/reference/schemas/biomcp-nci-trial-cards-15/) | [`get trial`](/reference/commands/get-trial/) |
| [`biomcp.nci-trial-page/17`](/reference/schemas/biomcp-nci-trial-page-17/) | [`search trial`](/reference/commands/search-trial/) |
| [`biomcp.orcid-works/10`](/reference/schemas/biomcp-orcid-works-10/) | [`author papers`](/reference/commands/author-papers/) |
| [`biomcp.organization-page/7`](/reference/schemas/biomcp-organization-page-7/) | [`search organization`](/reference/commands/search-organization/) |
| [`biomcp.pathway-card/12`](/reference/schemas/biomcp-pathway-card-12/) | [`get pathway`](/reference/commands/get-pathway/) |
| [`biomcp.pathway-events/8`](/reference/schemas/biomcp-pathway-events-8/) | [`pathway events`](/reference/commands/pathway-events/) |
| [`biomcp.pathway-genes/11`](/reference/schemas/biomcp-pathway-genes-11/) | [`pathway genes`](/reference/commands/pathway-genes/) |
| [`biomcp.pathway-page/10`](/reference/schemas/biomcp-pathway-page-10/) | [`search pathway`](/reference/commands/search-pathway/) |
| [`biomcp.pgx-annotation/7`](/reference/schemas/biomcp-pgx-annotation-7/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.pgx-annotations/7`](/reference/schemas/biomcp-pgx-annotations-7/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.pgx-card/6`](/reference/schemas/biomcp-pgx-card-6/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.pgx-diplotype/5`](/reference/schemas/biomcp-pgx-diplotype-5/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.pgx-discovery/2`](/reference/schemas/biomcp-pgx-discovery-2/) | [`search pgx`](/reference/commands/search-pgx/) |
| [`biomcp.pgx-guidelines/5`](/reference/schemas/biomcp-pgx-guidelines-5/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.pgx-page/8`](/reference/schemas/biomcp-pgx-page-8/) | [`search pgx`](/reference/commands/search-pgx/) |
| [`biomcp.pgx-recommendations/7`](/reference/schemas/biomcp-pgx-recommendations-7/) | [`get pgx`](/reference/commands/get-pgx/) |
| [`biomcp.phenotype-ancestors/2`](/reference/schemas/biomcp-phenotype-ancestors-2/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-card/7`](/reference/schemas/biomcp-phenotype-card-7/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-diseases/9`](/reference/schemas/biomcp-phenotype-diseases-9/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-genes/9`](/reference/schemas/biomcp-phenotype-genes-9/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-hierarchy/7`](/reference/schemas/biomcp-phenotype-hierarchy-7/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-matches/2`](/reference/schemas/biomcp-phenotype-matches-2/) | [`search phenotype`](/reference/commands/search-phenotype/) |
| [`biomcp.phenotype-search/7`](/reference/schemas/biomcp-phenotype-search-7/) | [`search phenotype`](/reference/commands/search-phenotype/) |
| [`biomcp.phenotype-synonyms/6`](/reference/schemas/biomcp-phenotype-synonyms-6/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.phenotype-xrefs/6`](/reference/schemas/biomcp-phenotype-xrefs-6/) | [`get phenotype`](/reference/commands/get-phenotype/) |
| [`biomcp.protein-card/14`](/reference/schemas/biomcp-protein-card-14/) | [`get protein`](/reference/commands/get-protein/) |
| [`biomcp.protein-complex-members/5`](/reference/schemas/biomcp-protein-complex-members-5/) | [`protein complex-members`](/reference/commands/protein-complex-members/) |
| [`biomcp.protein-complexes/7`](/reference/schemas/biomcp-protein-complexes-7/) | [`protein complexes`](/reference/commands/protein-complexes/) |
| [`biomcp.protein-domains/10`](/reference/schemas/biomcp-protein-domains-10/) | [`protein domains`](/reference/commands/protein-domains/) |
| [`biomcp.protein-features/8`](/reference/schemas/biomcp-protein-features-8/) | [`protein features`](/reference/commands/protein-features/) |
| [`biomcp.protein-function/5`](/reference/schemas/biomcp-protein-function-5/) | [`get protein`](/reference/commands/get-protein/) |
| [`biomcp.protein-isoforms/5`](/reference/schemas/biomcp-protein-isoforms-5/) | [`protein isoforms`](/reference/commands/protein-isoforms/) |
| [`biomcp.protein-page/6`](/reference/schemas/biomcp-protein-page-6/) | [`search protein`](/reference/commands/search-protein/) |
| [`biomcp.protein-sequence/6`](/reference/schemas/biomcp-protein-sequence-6/) | [`protein sequence`](/reference/commands/protein-sequence/) |
| [`biomcp.protein-structures/6`](/reference/schemas/biomcp-protein-structures-6/) | [`protein structures`](/reference/commands/protein-structures/) |
| [`biomcp.registered-keys/6`](/reference/schemas/biomcp-registered-keys-6/) | [`key list`](/reference/commands/key-list/), [`key set`](/reference/commands/key-set/), [`key remove`](/reference/commands/key-remove/) |
| [`biomcp.saved/1`](/reference/schemas/biomcp-saved-1/) | [`saved show`](/reference/commands/saved-show/), [`saved changed`](/reference/commands/saved-changed/), [`saved export`](/reference/commands/saved-export/), [`saved note`](/reference/commands/saved-note/), [`saved delete`](/reference/commands/saved-delete/), [`saved list add`](/reference/commands/saved-list-add/), [`saved list remove`](/reference/commands/saved-list-remove/) |
| [`biomcp.schema-catalog/5`](/reference/schemas/biomcp-schema-catalog-5/) | [`schema`](/reference/commands/schema/) |
| [`biomcp.store-clean/5`](/reference/schemas/biomcp-store-clean-5/) | [`store clean`](/reference/commands/store-clean/) |
| [`biomcp.study-card/9`](/reference/schemas/biomcp-study-card-9/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-copy-number/1`](/reference/schemas/biomcp-study-copy-number-1/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-files/5`](/reference/schemas/biomcp-study-files-5/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-mutations/2`](/reference/schemas/biomcp-study-mutations-2/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-page/7`](/reference/schemas/biomcp-study-page-7/) | [`search study`](/reference/commands/search-study/) |
| [`biomcp.study-profiles/5`](/reference/schemas/biomcp-study-profiles-5/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-sample-lists/6`](/reference/schemas/biomcp-study-sample-lists-6/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-samples/2`](/reference/schemas/biomcp-study-samples-2/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.study-structural-variants/1`](/reference/schemas/biomcp-study-structural-variants-1/) | [`get study`](/reference/commands/get-study/) |
| [`biomcp.switchable-sources/2`](/reference/schemas/biomcp-switchable-sources-2/) | [`source`](/reference/commands/source/), [`source list`](/reference/commands/source-list/) |
| [`biomcp.sync/8`](/reference/schemas/biomcp-sync-8/) | [`sync`](/reference/commands/sync/) |
| [`biomcp.trial-cards/16`](/reference/schemas/biomcp-trial-cards-16/) | [`get trial`](/reference/commands/get-trial/) |
| [`biomcp.trial-document-text/2`](/reference/schemas/biomcp-trial-document-text-2/) | [`trial document`](/reference/commands/trial-document/) |
| [`biomcp.trial-document/9`](/reference/schemas/biomcp-trial-document-9/) | [`trial document`](/reference/commands/trial-document/) |
| [`biomcp.trial-page/21`](/reference/schemas/biomcp-trial-page-21/) | [`search trial`](/reference/commands/search-trial/) |
| [`biomcp.vaers-summary/6`](/reference/schemas/biomcp-vaers-summary-6/) | [`search adverse-event`](/reference/commands/search-adverse-event/) |
| [`biomcp.variant-assertions/12`](/reference/schemas/biomcp-variant-assertions-12/) | [`variant assertions`](/reference/commands/variant-assertions/) |
| [`biomcp.variant-card/19`](/reference/schemas/biomcp-variant-card-19/) | [`get variant`](/reference/commands/get-variant/) |
| [`biomcp.variant-normalization/9`](/reference/schemas/biomcp-variant-normalization-9/) | [`variant normalize`](/reference/commands/variant-normalize/) |
| [`biomcp.variant-page/20`](/reference/schemas/biomcp-variant-page-20/) | [`search variant`](/reference/commands/search-variant/) |
| [`biomcp.variant-population/17`](/reference/schemas/biomcp-variant-population-17/) | [`variant population`](/reference/commands/variant-population/) |
| [`biomcp.variant-recurrence/14`](/reference/schemas/biomcp-variant-recurrence-14/) | [`variant recurrence`](/reference/commands/variant-recurrence/) |
| [`biomcp.wikipathways-sync/5`](/reference/schemas/biomcp-wikipathways-sync-5/) | [`sync`](/reference/commands/sync/) |

## Next

[Results](/results/) explains how to read a reply. [Commands](/reference/commands/) lists every command.
