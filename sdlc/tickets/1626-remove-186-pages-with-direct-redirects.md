# 1626 — Remove 186 pages with direct redirects

Status: COMPLETE.
Landed: edf28ea24c2fb683baa17d92b4eefd349d3da8bc

Depends on: 1624
Depends on: 1625

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

The site has about 248 pages, and every removed address redirects once to the closest page that remains. Reply formats are files for programs, explained on one short page.

## Why

Ian, 2026-12-21: "I agree with greatly stripping down the number of pages on the website. Make sure we're doing it in an SEO-friendly way as well."

On the same day `/reference/schemas/types/` crashed Safari on an iPhone again and again, and Ian asked: "That whole reference types section is really hard to read. What's the point of it for a user?" That page is 1.5 MB with about 28,600 elements and 640 entries in its own contents list. The next largest page is 287 KB. Its size is the likely cause of the crash; it hasn't been reproduced on a phone.

## Decisions

- Remove exactly the pages listed as `old` in `redirects.csv` (hosting repository, `sdlc/data/simpler-site/`): 157 help pages, 19 entity pages, 7 client pages, the 0.9 page, Use cases and the Articles index.
- `redirects.csv` replaces the targets in `redirects.json`. It has 648 rows, no chains, and covers all 137 current redirects. Its two `/connect` rows belong to the server and stay out.
- The reference generator stops making the 157 pages. `/reference/commands/help/` holds their useful content.
- The generated `/reference/schemas/` pages go. The site serves the JSON Schema files themselves at `/schemas/NAME.json`, from `crates/biomcp-types/schemas`. `/reference/schemas/` stays as one short page: what a reply looks like, with one example, how to read `status` and `problems`, and a plain list of links to the files.
- Each removed reply-format address redirects once to that page. Add those rows to the redirect map; `redirects.csv` was written before this decision.
- The build fails when a page's HTML is over 400 KB or has more than 8,000 elements, and names the page. Print today's largest ten first, and explain any change to these limits.
- `llms.txt` lists guides, Answers and sources, one link to the command list, and opens with the paragraph in `seo.md`. Relax the check that every page is listed to match.
- Markdown copies no longer show `goal`, `reader` or `verified`. The server keeps them out of search results (hosting 0184).
- Don't change the program's links here. Released copies need the redirects either way.

## Expected pages, written before the build

Main at `8acbca76f` has 592 pages, not counting the page for a missing address. This ticket removes 186 pages from `redirects.csv` and 158 reply-format pages, so **248 pages remain**. `redirects.csv` and the pages on main agree: every page it removes exists, every target is a page that stays, and no target is itself redirected.

`src/data/redirects.json` holds 481 rows: 323 from `redirects.csv` and 158 reply formats. The build adds a row for each `.md` copy, so `dist/redirects.json` holds 962. The 646 rows from `redirects.csv` include their `.md` copies.

Removed addresses:

- `/reference/commands/help-NAME/`, 157: adverse-event, article-citation-evidence, article-citations, article-pdf, article-recommendations, article-references, article-supplement, article-text, article, assay-count, assertions, author-papers, author, biomarker, cell-line-assay-count, cell-line, citation-evidence, citations, complex-members, complexes, config, diagnostic, disease, document, domains, drug, events, examples, exit, features, gene, genes, get-adverse-event, get-article, get-author, get-biomarker, get-cell-line, get-clingen, get-diagnostic, get-disease, get-drug, get-gene, get-gwas, get-pathway, get-pgx, get-phenotype, get-protein, get-study, get-trial, get-variant, get, grant, gwas, health, help, isoforms, key-alphagenome, key-check, key-list, key-ncbi, key-nci, key-oncokb, key-openfda, key-orcid, key-remove, key-semantic-scholar, key-set, key, mcp-config, network-ca_bundle, network-proxy, network, normalize, organization, papers, pathway-events, pathway-genes, pathway, pdf, pgx, phenotype, population, protein-complex-members, protein-complexes, protein-domains, protein-features, protein-isoforms, protein-sequence, protein-structures, protein, questions, recommendations, recurrence, references, relations, schema, search-adverse-event, search-article, search-author, search-biomarker, search-cell-line, search-diagnostic, search-disease, search-drug, search-gene, search-grant, search-gwas, search-organization, search-pathway, search-pgx, search-phenotype, search-protein, search-study, search-trial, search-variant, search, sequence, serve, skill-install, skill-list, skill-render, skill-status, skill, source-list, source, sources, store-clean, store, structures, study, supplement, sync-cbioportal-studies, sync-clingen, sync-ddinter, sync-ema, sync-fda-cdx, sync-fda-safety-signals, sync-gencc, sync-gnomad-constraint-v40, sync-gnomad-constraint-v41, sync-gtr, sync-hgnc, sync-orphadata, sync-purple-book, sync-who-ivd, sync-who-pq, sync-wikipathways, sync, text, trial-document, trial, variant-assertions, variant-normalize, variant-population, variant-recurrence, variant, version.
- `/user-guide/NAME/`, 19: adverse-event, article, author, biomarker, cell-line, diagnostic, disease, drug, gene, grant, gwas, organization, pathway, pgx, phenotype, protein, study, trial, variant.
- `/getting-started/mcp-clients/NAME/`, 7: chatgpt, check-connection, claude-code, codex, cursor, vs-code, what-the-tool-can-change.
- Others, 3: `/archive-0-9/`, `/articles/`, `/how-to/guide-workflows/`.
- `/reference/schemas/NAME/`, 158: biomcp-adverse-event-devices-8, biomcp-adverse-event-drugs-8, biomcp-adverse-event-faers-card-9, biomcp-adverse-event-identifiers-6, biomcp-adverse-event-maude-card-8, biomcp-adverse-event-narrative-7, biomcp-adverse-event-page-9, biomcp-adverse-event-reactions-8, biomcp-article-cards-12, biomcp-article-edges-15, biomcp-article-evidence-8, biomcp-article-page-14, biomcp-article-pdf-8, biomcp-article-recommendations-14, biomcp-article-supplement-9, biomcp-article-text-10, biomcp-author-card-8, biomcp-author-page-7, biomcp-author-paper-details-8, biomcp-author-papers-7, biomcp-biomarker-page-6, biomcp-biomarker-result-6, biomcp-cell-line-assay-count-8, biomcp-cell-line-card-11, biomcp-cell-line-chembl-9, biomcp-cell-line-filtered-page-4, biomcp-cell-line-identity-8, biomcp-cell-line-names-7, biomcp-cell-line-page-10, biomcp-cell-line-variants-9, biomcp-cell-line-xrefs-8, biomcp-diagnostic-card-6, biomcp-diagnostic-companion-7, biomcp-diagnostic-conditions-7, biomcp-diagnostic-genes-7, biomcp-diagnostic-methods-5, biomcp-diagnostic-page-8, biomcp-diagnostic-regulatory-4, biomcp-diagnostic-summary-2, biomcp-diagnostic-supplements-4, biomcp-disease-card-8, biomcp-disease-genes-11, biomcp-disease-hierarchy-7, biomcp-disease-hpo-page-1, biomcp-disease-incidence-9, biomcp-disease-page-7, biomcp-disease-phenotypes-11, biomcp-disease-prevalence-3, biomcp-disease-sites-7, biomcp-disease-survival-9, biomcp-disease-synonyms-7, biomcp-disease-validity-1, biomcp-disease-xrefs-7, biomcp-drug-approvals-10, biomcp-drug-batch-1, biomcp-drug-card-9, biomcp-drug-civic-15, biomcp-drug-crl-card-1, biomcp-drug-crl-page-1, biomcp-drug-essential-medicines-2, biomcp-drug-fda-page-9, biomcp-drug-indications-11, biomcp-drug-interactions-10, biomcp-drug-label-9, biomcp-drug-label-history-2, biomcp-drug-markets-3, biomcp-drug-page-9, biomcp-drug-purple-book-page-2, biomcp-drug-purple-book-products-2, biomcp-drug-recall-card-5, biomcp-drug-recall-page-6, biomcp-drug-regulatory-9, biomcp-drug-safety-communication-2, biomcp-drug-safety-communications-2, biomcp-drug-safety-signal-page-1, biomcp-drug-sections-6, biomcp-drug-targets-10, biomcp-drug-who-card-5, biomcp-drug-who-page-7, biomcp-drug-withdrawal-page-1, biomcp-drug-xrefs-7, biomcp-error-5, biomcp-gene-cards-16, biomcp-gene-page-10, biomcp-grant-page-2, biomcp-gwas-ancestries-7, biomcp-gwas-association-8, biomcp-gwas-loci-5, biomcp-gwas-page-10, biomcp-gwas-study-8, biomcp-gwas-study-page-3, biomcp-health-7, biomcp-help-7, biomcp-key-6, biomcp-key-check-1, biomcp-nci-trial-cards-15, biomcp-nci-trial-page-17, biomcp-orcid-works-10, biomcp-organization-page-7, biomcp-pathway-card-12, biomcp-pathway-events-8, biomcp-pathway-genes-11, biomcp-pathway-page-10, biomcp-pgx-annotation-7, biomcp-pgx-annotations-7, biomcp-pgx-card-6, biomcp-pgx-diplotype-5, biomcp-pgx-discovery-2, biomcp-pgx-guidelines-5, biomcp-pgx-page-8, biomcp-pgx-recommendations-7, biomcp-phenotype-ancestors-2, biomcp-phenotype-card-7, biomcp-phenotype-diseases-9, biomcp-phenotype-genes-9, biomcp-phenotype-hierarchy-7, biomcp-phenotype-matches-2, biomcp-phenotype-search-7, biomcp-phenotype-synonyms-6, biomcp-phenotype-xrefs-6, biomcp-protein-card-14, biomcp-protein-complex-members-5, biomcp-protein-complexes-7, biomcp-protein-domains-10, biomcp-protein-features-8, biomcp-protein-function-5, biomcp-protein-isoforms-5, biomcp-protein-page-6, biomcp-protein-sequence-6, biomcp-protein-structures-6, biomcp-registered-keys-6, biomcp-saved-1, biomcp-schema-catalog-5, biomcp-store-clean-5, biomcp-study-card-9, biomcp-study-copy-number-1, biomcp-study-files-5, biomcp-study-mutations-2, biomcp-study-page-7, biomcp-study-profiles-5, biomcp-study-sample-lists-6, biomcp-study-samples-2, biomcp-study-structural-variants-1, biomcp-switchable-sources-2, biomcp-sync-8, biomcp-trial-cards-16, biomcp-trial-document-9, biomcp-trial-document-text-2, biomcp-trial-page-21, biomcp-vaers-summary-6, biomcp-variant-assertions-12, biomcp-variant-card-19, biomcp-variant-normalization-9, biomcp-variant-page-20, biomcp-variant-population-17, biomcp-variant-recurrence-14, biomcp-wikipathways-sync-5, types.

## Page sizes

Largest pages on main before this change. The limits stay at 400 KB and 8,000 elements: only the page that crashed is over them.

| Page | KB | Elements |
| --- | --- | --- |
| `/reference/schemas/types/` | 1566 | 32172 |
| `/reference/schemas/biomcp-trial-cards-16/` | 292 | 5591 |
| `/sources/vaers/` | 249 | 4538 |
| `/reference/schemas/biomcp-gene-cards-16/` | 234 | 4335 |
| `/results/` | 218 | 3915 |
| `/reference/schemas/biomcp-article-cards-12/` | 215 | 3860 |
| `/getting-started/remote-http/` | 210 | 3709 |
| `/concepts/progressive-disclosure/` | 206 | 3614 |
| `/reference/schemas/biomcp-protein-card-14/` | 199 | 3582 |
| `/drugs-and-safety/labels/` | 197 | 3468 |

After it, the largest is `/sources/vaers/` at 162 KB and 2,917 elements. Every page shrinks by the shorter menu.

## Facts moved to a kept page

- How grant rows count: the NIH RePORTER source page.
- What label text search and the mechanism filter match: Read a drug's FDA label.
- Finding an author, and what an author ID means: Search and read biomedical literature.
- Links from one kind of record to another, from `help relations`: Entities and sections.
- Each key's field in `config.json`, from the `help key` pages: `biomcp key set`.
- Problem codes and local error values, from the shared types page: Reply envelope.
- Topics of `biomcp help` that are not commands: `biomcp help`, with a link to the page for each.

Everything else a reader needs was already on a kept page.

## Starts from

`site/scripts/gen-reference.mjs`, `site/src/data/redirects.json`, `site/product.config.mjs` (menu, `spine`, `sectionNames`), `site/scripts/agent-files.mjs`, `site/scripts/check.mjs`, `site/src/components/Head.astro`, `site/astro.config.mjs`.

## Keeps

Every kept address, `llms-full.txt`, `llms-reference.txt`, and a working answer for each reply-schema link the program prints.

## Proof

- Expected: about 248 pages, with the exact count written here before building; no generated schema page; every schema file opens at its address and equals the checked-in one; `dist/redirects.json` holds the `redirects.csv` rows without `/connect`, plus one row for each removed reply-format address and its `.md` copy.
- The size check fails on today's site and names `/reference/schemas/types/`.
- 1624's address check passes with no exception.
- Every documentation link the 1.0.0 program prints resolves in at most one redirect.
- `make docs-check` and `make site-build` pass.
