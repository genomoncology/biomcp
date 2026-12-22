# 1633 — Markdown replies put the answer first in readable tables

Status: COMPLETE.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer met repeated column names and raw JSON in cells.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 4.
Found in: 1.0.0.
Files: crates/biomcp/src/view/mod.rs, crates/biomcp/src/view/hints.rs, crates/biomcp/src/view/article.rs, crates/biomcp/src/key_order.rs, tests/cases/pathway/markdown.yaml, tests/cases/local/markdown-answer-first.yaml, release/notes.md
After: 1630
Depends on: 1630

## Outcome

`--format md` opens with the answer, and each table column has its own clear name and plain values.

## Evidence

Released 1.0.0, 2026-12-21, `biomcp search trial --condition melanoma --status recruiting --limit 3 --format md`:

- The reply opens with "Next" and a long paging command, then Page and Query. The first trial is about 40 lines down.
- The table has 18 columns. Items, Total, Date and Kind each appear twice, because only the last part of a nested name is shown.
- Cells hold JSON, such as `["Nivolumab","Relatlimab"]`.

`markdown` in `crates/biomcp/src/view/mod.rs` follows the JSON's sorted keys (`key_order::sorted`), so other replies share the order.

## Decisions (PM, 2026-12-21)

- Order: an error, or a status that is not complete; then result, problems, sources, page, next, query. JSON order doesn't change.
- A repeated column name takes its parent's name: "Conditions", "Interventions", "Start date". Where a list has its own total, show the total only when it is larger than the list shown: "Nivolumab, Relatlimab, Ipilimumab (4 in all)".
- Lists in cells are joined with commas. Dates show the date, with "estimated" when the source says so.
- Search tables show at most eight columns, starting with the record's ID and title. One line under the table names the fields left out, so nothing disappears silently.
- JSON stays the default output ([decision](../decisions/what-does-a-command-print.md)).
- Markdown layout may change in a 1.0.x release, because [scripts rely on JSON](../decisions/does-biomcp-keep-old-names-and-formats-working.md). JSON replies must not change.

## Starts from

`crates/biomcp/src/view/mod.rs` (`markdown`, `table`, `leaf_paths`, `label`), `view/hints.rs`, `view/article.rs`, `crates/biomcp/src/key_order.rs`.

## Keeps

Markdown shows nothing the JSON lacks. Partial results and source failures stay visible. MCP replies don't change.

## Proof

- Recorded cases for trial, article, variant, gene and drug searches: the first record appears within ten lines, no column name repeats, and no cell starts with `[` or `{`. The trial case fails all three today.
- A partial reply states that it is partial before its results.
- Re-record the site examples this changes, and list them.

## Report

- `view/table.rs` builds the tables, `view/search.rs` lists the columns that lead each search, and `key_order::answer_first` puts the reply in reading order. The `fetch` tool's text keeps the old order and tables, and a test pins that.
- **Cells:** a list shows its total only when it is longer than what is shown. A date shows "(estimated)" when the registry says so. A date the source wrote as free text shows that text.
- **Column names:** `ID`, `URL`, `DOI`, `PMID`, `PMCID`, `NCT` and `HGNC` keep their capitals. A repeated name takes its parent's.
- **Search tables:** the leading columns come from a list per search. A search whose fields all fit in eight columns shows them all. Otherwise the line under the table names the rest. A field that only repeats a shown one of the same name isn't listed.
- **Variant search** was a page of nested headings for each variant. It is now one row for each. Transcripts, source terms and other nested parts are named as left out.
- **Not changed:** cell line, grant, GWAS, FDA companion diagnostic and Purple Book searches hold nested records and still print a block for each record. Pathway search already printed one table.
- **Changed in review, names only:** variant search says "Identifiers", not "Other IDs", since that column can repeat the row's own ID. Drugs@FDA search says "Original approval date", "Latest submission type" and "Latest submission status", not "Date", "Submission type" and "Status". Adverse event search says "Serious code", not "Code". Article search names the ranks each source gave as "Found by pubmed", not "Pubmed", which read as if the source itself was left out.
- **Failing first:** the six cases in `tests/cases/view-first/` (trial, article, variant, gene, drug and a partial reply) state the exact opening of the reply. All six fail with the program code from before this change and pass with it. They use a new check, `starts_with`, for Markdown steps. For the five searches the first record is on line 7 of the reply.
- **Site examples:** only `qs-search-gene` changed, and it is recorded again. No page shows it. The example check finds the other four Markdown examples unchanged.
- **Runs, on the branch with main merged:** 46 recorded cases that read Markdown and 218 program tests that touch help, errors, sources and Markdown pass, as do lint and the ratchets. No full check was run, as asked.

### Melanoma trials, first 25 lines

`biomcp search trial --condition melanoma --status recruiting --limit 3 --format md`. The live search returned different trials in the two calls, and long lines are cut here.

Before (released 1.0.0):

````text
## Next

**disambiguate:**

```sh
biomcp search trial --condition Melanoma --exact-condition --limit 3 --status RECRUITING
```

**page:**

```sh
biomcp search trial --condition melanoma --limit 3 --next-page biomcp:ctgov-page:v1:228ffac1c2a962b523e77892ab424918cae31583f2829797ca79cfc7dcde41b2 --offset 3 --status RECRUITING
```

## Page

**offset:** 0

**returned:** 3

**total:** 479

## Query

### Condition
````

After:

````text
## Result

### Items

| NCT ID | Title | Status | Phases | Conditions | Interventions | Sponsor | Start date |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NCT06418204 | Assessing Benefits and Harms of Cannabis/Cannabinoid Use Among Cancer Patients Treated in Community Oncology Clinics | RECRUITING |  | Breast Carcinoma, Colorectal Carcinoma, Lung Non-Small Cell Carcinoma (5 in all) | Non-interventional Study | Wake Forest University Health Sciences | 2025-01-30 |
| NCT06774989 | Real-life Pharmacological Monitoring of Encorafenib-Binimetinib in the Treatment of Metastatic Melanoma | RECRUITING |  | Melanoma (Skin) |  | Assistance Publique - Hôpitaux de Paris | 2025-01-02 |
| NCT06206707 | FMT in Checkpoint Inhibitor-mediated Diarrhea and Colitis | RECRUITING | NA | Diarrhea, Colitis, Malignant Melanoma (4 in all) | Faecal Microbiota Transplantation (FMT), Placebo | University of Aarhus | 2024-01-23 |

Fields left out: Acronym, Has results, Official title, Primary completion date, Updated, URL. `--format json` shows them.

**attribution:** ClinicalTrials.gov; source-native discovery, no eligibility assessment

### Source updated

**timezone:** in-value

**value:** 2026-12-21T10:00:04Z

## Sources

**count:** 479

### Notices
````

### One search each, after

`biomcp search article 'BRAF melanoma' --limit 3 --format md`

````text
## Result

### Items

| PMID | Title | Journal | Date | First author | DOI | Types |
| --- | --- | --- | --- | --- | --- | --- |
| 33558987 | BRAF Heterogeneity in Melanoma. | Current treatment options in oncology | 2021-02-08 | Ito T | 10.1007/s11864-021-00818-3 | review |
| 33982546 | Histopathologic classification and prognostic factors of melanoma: a 2021 update. | Italian journal of dermatology and venereology | 2021-06 | Bobos M | 10.23736/S2784-8671.21.06958-3 | review |
| 19282848 | Braf(V600E) cooperates with Pten loss to induce metastatic melanoma. | Nature genetics | 2009-05 | Dankort D | 10.1038/ng.356 |  |

Fields left out: Author count, Electronic date, PMCID, License not checked, Open access, Open access source. `--format json` shows them.
````

`biomcp search variant --gene BRAF --protein V600E --limit 3 --format md`

````text
## Result

### Items

| ID | Protein change | Coding change | Genes | Identifiers | Source |
| --- | --- | --- | --- | --- | --- |
| chr7:g.140753335\_140753336delinsTT | p.Val600Glu | c.1799\_1800delinsAA | BRAF | rs121913377 | myvariant |
| chr7:g.140753336A>T | p.Val600Glu | c.1799T>A | BRAF | rs113488022, clinvar:13961 | myvariant |

Fields left out: Component terms, Representations, Namespace, Component, Gene, Matched, Transcript. `--format json` shows them.

**build:** GRCh38
````

`biomcp search gene BRAF --limit 3 --format md`

````text
## Result

### Items

| HGNC ID | Symbol | Name | Location | Locus group | Status | Matched field | Matched text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HGNC:1097 | BRAF | B-Raf proto-oncogene, serine/threonine kinase | 7q34 | protein\_coding | approved | symbol | BRAF |
| HGNC:379 | AKAP9 | A-kinase anchoring protein 9 | 7q21.2 | protein\_coding | approved |  |  |
| HGNC:43877 | BANCR | BRAF-activated non-protein coding RNA | 9q21.11-q21.12 | non\_coding\_rna | approved |  |  |

## Sources
````

`biomcp search drug pembrolizumab --limit 3 --format md`

````text
## Result

### Items

| ID | Name | Type | Matched name | Source | URL | Identity level |
| --- | --- | --- | --- | --- | --- | --- |
| 187051801 | pembrolizumab | antibody | generic | mychem | https\://mychem.info/v1/query?q=\_id:187051801 | unknown |
| DPT0O3T46P | Pembrolizumab | INGREDIENT SUBSTANCE | generic | mychem | https\://mychem.info/v1/chem/DPT0O3T46P | unknown |
| 0006-3026 | KEYTRUDA | HUMAN PRESCRIPTION DRUG | generic | mychem | https\://mychem.info/v1/chem/0006-3026 | unknown |

**total:** 15
````
