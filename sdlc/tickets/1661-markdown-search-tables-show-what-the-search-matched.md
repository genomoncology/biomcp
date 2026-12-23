# 1661 — Markdown search tables show what the search matched

Status: COMPLETE.
Landed: 7673a146955be4133f7609d46bce8b2853c7b639

Worth: B, because someone reading a search in the terminal misses the sentence the search found, or reads another transcript's change as the variant's own. JSON replies are right.

Reported by: the adversarial review of 1.0.1 on December 22, 2026, findings 2, 3 and 4. All three were reproduced the same day on 1e9005028, whose Markdown view is the one in 1.0.1.

Files: `crates/biomcp/src/view/search.rs`, `crates/biomcp/src/view/table.rs`, `crates/biomcp/src/view/tests.rs`, `tests/cases/`, `site/` and `docs/` examples that show a search table, `release/notes.md`

Milestone: the release after 1.0.1. Do not land it before 1.0.1 is published.

## Outcome

With `--format md`, a search table shows what the search matched, and a list in a cell can't be misread.

- `search article 'BRAF V600E resistance to vemurafenib' --source litsense --limit 2` shows the sentence found for each paper. 1.0.0 printed it; 1.0.1 lists "Section, Text" under "Fields left out".
- `search variant --gene CDKN2A --protein 'R80*' --limit 3` shows only `p.Arg80\*` and its coding change for chr9:g.21971121G>A. Today the row also shows p.Pro94Leu, the change in a transcript that did not match.
- `search trial --variant "KRAS G12C" --limit 5` shows NCT03948763's conditions so that a reader can count them. Today "Neoplasms, Carcinoma, Non-Small-Cell Lung, Pancreatic Neoplasms (4 in all)" looks like four conditions and is three.

PM decision, December 22, 2026:

- The article table gets a column `Sentence` from `sentence/text`, right after `Title`. It shows only when a row has one, like the other columns.
- When any transcript of a variant row is marked `matched`, the change columns show the matched transcripts only. When none is marked, they show all, as now. "Fields left out" says that other transcripts' changes were left out.
- Several values in one cell are joined with `; ` in every search table. "(4 in all)" stays.

## Starts from

`SEARCHES` in `view/search.rs` holds the columns. `cells`, `parts` and `write` in `view/table.rs` gather and join them.

## Keeps

JSON and MCP replies, the eight-column limit, the order of the other columns, and which fields are named as left out.

## Proof

- Cases on the replies above fail on main and pass here. The expected values come from the source's own reply, not from BioMCP's JSON.
- Every search table in the case suite is read once for a joined list whose values hold a comma, and the ticket lists what changed.

## Defers

Nothing.

## Where this stands

- **What changes:** the article table gets the `Sentence` column; a variant row with a matched transcript shows only the matched transcripts' changes, and the line under the table says so; every table in a search reply joins the values of a cell with `; `.
- **What gets deleted:** nothing.
- **What proves it:** new cases on the recorded replies of the three searches above, unit tests of the table, and a before-and-after comparison of every recorded search.
- **Two files the ticket doesn't list:** `view/mod.rs`, which tells the tables which joiner to use, and one argument in `view/article.rs`. Gene regions, author papers, Purple Book products, companion diagnostics and one gene–drug search print their rows without `SEARCHES`, so a change there alone would miss them.

Done. The report has the details.

## Report

**Red, then green.** With the program built before the change, `view-first/` gives 4 passed and 5 failed: the three new cases (`article-sentence`, `variant-matched`, `trial-conditions`) and the two whose tables hold lists (`trial`, `variant`). With the change, all recorded cases pass: 2,161 passed, 2 left out by default. After that run, only the paging token in the recorded trial reply changed, to a stand-in, because the public scan reads the real one as a secret. The `view-first/` and trial cases passed again afterwards.

**Where the expected values come from.** The changes, the sentences and the conditions are those in the recorded MyVariant, LitSense, PubMed and ClinicalTrials.gov replies.

**The LitSense case holds two papers, not the two the search returns first.** One of the two papers in the review's reply, PMID 31085763, has no license that lets us publish its text. LitSense also changes which papers lead from one hour to the next. The case keeps two sentences from CC BY papers out of the same search's reply, unchanged and in order, with their license records. One is the longest in that reply, 760 characters.

**Every recorded search was run before and after.** That is 531 case files and 1,231 search steps, of which 643 print a table of rows. Apart from page IDs and times, these are the only changes:

| Part of the reply | Column | Cells changed | Values holding a comma |
| --- | --- | --- | --- |
| Trial rows | Conditions | 249 | yes, such as `Lung Cancer, Nonsmall Cell` and `Neoplasm, Colorectal` |
| Trial rows | Interventions | 273 | yes, such as `Sunitinib, Imatinib dosage, Dasatinib, Reveratinib` |
| Trial rows | Phases, Matched arms | 88 and 2 | no |
| Variant rows | Review status | 1 | yes, `criteria provided, single submitter` |
| Variant rows | Identifiers, Classification | 59 and 3 | no |
| Variant rows | Protein change, Coding change | 4 and 10 | no; most of these now show only the matched transcripts |
| Article rows | Types | 8 | no |
| Article rows | Sentence | new in 1 case | one value each |
| Drug rows | Application numbers, Matched in, Drugs | 13, 6 and 5 | no |
| Purple Book references | Bla candidates | 6 | no |
| Protein rows | Gene names | 6 | no |
| Gene–drug rows | Pmids | 20 | no |
| Gene regions | three PMID columns | 24 | no |
| Author papers | Authors, Types | 14 and 1 | no |
| Notices | Names, Phrases, Spellings, Codon | 139 | not checked one by one |

**The notices of a search reply use `; ` too.** The decision says every search table. One rule for the whole reply is simpler, and drug names can hold commas. Tables in `get` replies still use commas.

**The variant rule, live.** The R80* search shows `p.Arg80\*` and `c.238C>T` and names other transcripts' changes as left out. A region search and an rsID query mark no transcript, and their rows keep all their changes and don't have the extra words. The words also don't appear when the transcripts left out state the same change as the one shown.

**A long sentence.** Each row stays on one raw line with the same number of cells. A bar in a sentence is escaped and a line break becomes a space. A terminal wraps the row as it wraps a long title. The sentence is shown whole.

**Site and docs pages.** The only recorded search table is `site/examples/qs-search-gene`. It has no lists and doesn't change, so nothing was re-recorded. `release/notes.md` has a new line that starts "After 1.0.1"; put the version number in when it is known.

**Left as they are**

- A value can itself hold `; `. In the live KRAS G12C search, NCT05254184 has one intervention named "Pooled Mutant KRAS-Targeted Long Peptide Vaccine 0.3mg each; 1.8mg total peptides". No recorded search has one.
- `search variant --gene CDKN2A --coding 'c.281C>T'` answers from ClinVar, whose own name for the record says `c.238C>T`. The row doesn't say that the search matched another transcript's name.

**Also passing:** lint, the ratchets, formatting, `make site-build` and `scripts/check_docs.py`. `make handoff-check` was not run, on instruction.
