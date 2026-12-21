# 1372 — claims-state-their-coverage

Status: COMPLETE.
Landed: 14e101dd65b0d3a92449c162cfa6c2722e0dc5f5

Milestone: 10

## Outcome

A reply's status and its answer sentence claim only what the read covered. The adapter carries the requested scope, the native slots read, the source's total when known, the next position and any unresolved members to the existing status and wording functions. A page can be complete as a page; a total, a best-ranked hit or an earliest date is complete only when the unread rest can't change it. Starting with the routes the analysis names:

1. `search diagnostic --source fda-510k --aggregate product-code`: when the product-code groups account for fewer records than the reported total, the status is partial and the reply says how many records the groups cover. A reached term limit alone doesn't downgrade.
2. `search drug --source fda-dsc`: a communication whose text wasn't read isn't counted as searched, and the reply is partial and names it.
3. The five Monarch forms (`search phenotype TEXT`, `get phenotype HP:… genes`, `get phenotype HP:… diseases`, `get disease ID genes`, `get disease ID phenotypes`), `search grant` (RePORTER), `search article --source pubtator`, `search disease TEXT` (OLS), `search trial` (ClinicalTrials.gov and NCI), `get drug CHEMBL… targets` and `indications`, and the ChEMBL, Open Targets and MyChem branches of `search drug`: an empty or short native page at an offset below the source's own total is never complete. The reply keeps the source's total (OLS no longer turns `numFound=4` into a total of zero) and either offers a reachable next page or says the read is partial.
4. `search drug --source fda-safety-signals` with a past quarter that isn't in the shipped or cached archive list doesn't say "FDA has not yet published" unless the live archive list was read.

The same evidence drives the typed MCP counterparts named in the analysis.

## Why

Mechanism 1 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked first (about 16 scenarios prevented for 26 units of change). **The analysis marks it as blocking 1.0.** The shared status function can't see a failed child request, an unexamined candidate or an older revision once an adapter has reduced it to a successful row or an empty list. On December 2, FDA's 510(k) total was 176,830 and the listed groups accounted for 151,562, yet the reply said `complete`; the PM rechecked that mismatch. The analysis's evidence lines: `crates/biomcp-adapters/src/native_window.rs:14–30,91–103`, `crates/biomcp-query/src/diagnostic/device_search.rs:161–175`, `crates/biomcp-query/src/drug/drugsfda/history_settle.rs:11–31`, `crates/biomcp-query/src/disease/validity.rs:175–229`, and the shared status at `crates/biomcp-query/src/status.rs:135–147,274–307`, `crates/biomcp-types/src/response/status.rs:3–14` and `crates/biomcp/src/incomplete.rs:29–83`.

## Proof

- Proof: regression witnesses on 56f25ca7e. The analysis ran these on the f7ac21c53 candidate and traced the same code at 56f25ca7e; rerun each on 56f25ca7e and record the failing reply:
  - Item 1, live: `biomcp search diagnostic --source fda-510k --aggregate product-code --format json` gives `complete`, `sum_matches_total: false`. Capture it as a recording for the case.
  - Item 2: `biomcp --replay tests/replies/drug/fda-dsc-unread search drug tofacitinib --source fda-dsc --exact-term` gives `complete` with 44 of 45 texts searched; `tests/cases/drug/fda-dsc-unread.yaml:3–22,45–48` expects that today.
  - Item 3: empty the first native hits array while keeping the total in `tests/replies/phenotype/headache-synthetic`, `tests/replies/article/pubtator/pubtator-words`, `tests/replies/disease/ols-source-rows` and `tests/replies/trial/exact-condition-no-registered-name` (also drop the ClinicalTrials.gov next token), then run `search phenotype headache --source monarch`, `search article 'next-generation sequencing recommendations advanced cancer ESMO' --source pubtator --exact-term`, `search disease SLC6A1 --limit 12` and `search trial --condition 'neuronal ceroid lipofuscinosis' --limit 1`. Each gives `complete` with zero returned against a positive total. RePORTER: `search grant --investigator "Pasi Janne" --limit 3` on a recording with total 70 and no rows gives `complete`, 0 of 70, no next.
- Proof: outside-in CLI and typed-MCP cases for each item from real saved replies, response-edited only where the analysis edited them, plus one case per family showing an honest bounded page with a reachable next page stays complete.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from, 510(k): `crates/biomcp-adapters/src/fda_510k/counts.rs:29–36,53–60`, `crates/biomcp-query/src/diagnostic/device_search.rs:97–125,161–175`; taught at `docs/cautions.md:216`.
- Starts from, FDA DSC: `crates/biomcp-adapters/src/fda_dsc/read.rs:95–109`, `crates/biomcp-fetch/src/lib.rs:508–524`, `crates/biomcp-query/src/drug/dsc.rs:59–71,85–105`.
- Starts from, Monarch: `crates/biomcp-adapters/src/monarch/raw.rs:17–25`, `monarch/mod.rs:115–135`, `monarch/phenotype/raw.rs:162–173`, `monarch/phenotype/associations.rs:40–52`; `crates/biomcp-query/src/phenotype/mod.rs:50–87`, `phenotype/associations.rs:38–74`, `disease/monarch.rs:63–95`.
- Starts from, others: RePORTER `crates/biomcp-adapters/src/nih_reporter/search.rs:127–149`, `crates/biomcp-query/src/grant.rs:39–56`; PubTator `crates/biomcp-adapters/src/pubtator/search.rs:9–17,45–68,86–95`, `crates/biomcp-query/src/article/page.rs:229–259`; OLS `crates/biomcp-adapters/src/ols/raw.rs:26–32`, `ols/search.rs:50–69`, `crates/biomcp-query/src/disease/ols.rs:46–60,71–74`; ClinicalTrials.gov `crates/biomcp-adapters/src/ctgov/raw.rs:28–30,60–77`, `ctgov/mod.rs:195–232`, `crates/biomcp-query/src/trial.rs:128–140,314–325`; NCI `crates/biomcp-adapters/src/nci/mod.rs:70–76,202–209`, `crates/biomcp-query/src/trial/nci.rs:114–145`; ChEMBL `crates/biomcp-adapters/src/chembl/mod.rs:91–104,119–150`, `chembl/pages.rs:61–65,130–134,193–197`; Open Targets `crates/biomcp-adapters/src/opentargets/mod.rs:68–76`; MyChem search `crates/biomcp-adapters/src/mychem/raw.rs:17–22`, `mychem/mod.rs:183–212`; `crates/biomcp-query/src/drug/native.rs:42–85,120–139,178–191`, `drug/native/sections.rs:35–65,171–201`; FDA signals `crates/biomcp-adapters/src/fda_signals/archive.rs:15–29`, `fda_signals/read.rs:71–76,162–179`, `crates/biomcp-query/src/drug/signals.rs:41–51,73–76`.
- Starts from, controls to reuse: ClinicalTrials.gov site counts `crates/biomcp-adapters/src/ctgov/site_count.rs:116–143` and MyVariant search `crates/biomcp-adapters/src/myvariant/search.rs:59–76`. Route inventory: analysis section 4, A3.

## Keeps

- Keeps: bounded pages, which aren't forced to read the whole source; the existing status, wording, native window and source outcome types, extended rather than replaced; explicitly single-page operations such as cBioPortal recurrence.

## Defers

- Defers: the CIViC protein fallback (analysis A3 row 5) until the clinical question in analysis section 6 is answered; MyChem name ranking, Cellosaurus and PubMed DOI candidates to 1374 (identity-needs-evidence); the Drugs@FDA duplicate boundary to 1375 (combined-results-share-a-revision).

## Changes

- Changes: the native window and status owners, the adapters and queries named above, and their cases. The change spans many routes, so it lands alone or after the others.
