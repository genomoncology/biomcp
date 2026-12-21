# 1302 — no-route-record-types-stated

Status: COMPLETE.
Landed: ff9400da5692817f7bfd7b845c0acdeb4cb19845

Milestone: 10

## Outcome

Every record type the review lists as having no BioMCP route gets a stated "no route" in help and in the reply that meets it, instead of a silent empty or a failure.

## Why

Design step 1 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) ("partly, with no written no route"); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- The list is the record's "Step 1: record types and routes": MyVariant.info SNPedia (`get variant rs1801133 snpedia`), cBioPortal expression profiles, GWAS studies under `study` (`get study GCST000035` is `absent`, no step to `get gwas`), CPIC alleles, ClinPGx variant-kind annotations by gene, HGNC gene groups, ClinGen dosage regions (`search gene "16p11.2 recurrent region"`), Reactome reactions (`get pathway R-HSA-5675206`), non-human Complex Portal and WikiPathways records, WHO prequalified vaccines, Open Targets targets and diseases, EMA referrals, veterinary labels (`get drug carprofen label --label-section indications_and_usage`), MeSH disease IDs (`get disease MESH:D006816`), SEER prevalence, humanitarian device exemptions, De Novo devices, grant publications and patents, Europe PMC patents and theses (`get article PAT:US2020123456`), Bookshelf IDs (`get article NBK554742`), ORCID employment and funding, PubTator relations.
- Where a record type has a route under another command (GWAS studies), the reply names that route instead.

## Proof

- Proof: Outside-in cases on recorded replies for a sample covering each source above: each reply states no route or names the route that serves it.

## Starts from

- Starts from: help sources text and the routes that meet each record type.

## Keeps

- Keeps: Routes that exist.

## Defers

- Defers: nothing.

## Changes

- Changes: help text, the named routes, matching cases.
