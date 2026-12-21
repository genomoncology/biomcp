# 1375 — combined-results-share-a-revision

Status: COMPLETE.
Landed: a9e416cd1ed776d1792dcd45131921fdcda3d794

Milestone: 10

## Outcome

A result built from several pages or files is bound to compatible source observations:

1. Drugs@FDA whole-set sort and filter (`search drug --source drugsfda --sort original-approval`) checks distinct application IDs across pages. A repeated ID at a page boundary makes the read partial or triggers a re-read; the reply never says it read all 515 applications when it holds 514 distinct ones.
2. Orphadata epidemiology (`get disease … prevalence --source orphadata`): each contribution keeps its own file's version and release. When the prevalence and age or inheritance files carry different `JDBOR.version` values, the reply attributes each part to its own release or says the releases differ; it never stamps the first file's release on rows from the other.
3. FDA PMA detail paging binds later pages to the first page's release, or says it can't.

## Why

Mechanism 4 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked fourth (2 scenarios for 7 units). **The analysis marks it as blocking 1.0.** Equal row counts and atomic file installs both let a mixed collection through: counts still agree after a page boundary shifts, and the Orphadata attribution names only one release. The analysis's evidence lines: `crates/biomcp-adapters/src/drugsfda/whole.rs:30–53`, `crates/biomcp-adapters/src/orphadata/raw.rs:178–188` and `crates/biomcp-query/src/drug/drugsfda/applications.rs:93–117`.

## Proof

- Proof: regression witnesses on 56f25ca7e. The analysis ran these on the f7ac21c53 candidate and traced the same code at 56f25ca7e; rerun each on 56f25ca7e:
  - Item 1: in `tests/replies/drug/sponsor-original-approval`, set the second SANDOZ page's first application to the first page's last (`NDA021817` in place of `NDA021877`), then run `search drug --source drugsfda --applicant SANDOZ --sort original-approval --limit 50`: `complete`, 515 read, 514 distinct.
  - Item 2: copy `tests/replies/disease/orphadata-synthetic`, change only the age file's `JDBOR` version to `OTHER-SYNTHETIC-RELEASE`, run `sync orphadata` then `get disease Orphanet:900001 prevalence --source orphadata`: `complete`, inheritance present, one release in the attribution.
- Proof: outside-in CLI and typed-MCP cases for both, plus a control where both files share a release and pages don't overlap.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp-adapters/src/drugsfda/whole.rs:29–58`, `crates/biomcp-adapters/src/drugsfda/mod.rs:180–205`, `crates/biomcp-query/src/drug/drugsfda/applications.rs:37–41,93–117`, `tests/cases/drug/sponsor-original-approval.yaml:435–465`; `crates/biomcp-adapters/src/orphadata/raw.rs:178–188,205–211`, `crates/biomcp-fetch/src/bundle/set.rs:116–147`, `crates/biomcp-adapters/src/orphadata/read.rs:65–69,90–97`, `tests/cases/disease/orphadata-synthetic.yaml:2–6`; `crates/biomcp-adapters/src/fda_pma/detail.rs:40–65,124–146`. Control: WikiPathways GPML and PVJSON revision equality, `crates/biomcp-adapters/src/wikipathways/pvjson.rs:98–106`.

## Keeps

- Keeps: files a publisher versions independently, reported as separate observations rather than refused; plain bounded supplement pages.

## Defers

- Defers: releases read in a separate request (ClinicalTrials.gov `/version`, Reactome, Cellosaurus, ChEMBL, Open Targets, OncoKB, ClinVar gene counts) to 1377 (copy-date-in-every-reply), which dates the registry check; no real conflict was observed on those.

## Changes

- Changes: the Drugs@FDA whole-set reader, the Orphadata bundle read and attribution, the FDA PMA detail pager, and their cases.
