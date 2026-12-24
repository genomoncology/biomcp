# 1666 — A brand's numbers say whose they are

Status: COMPLETE.
Landed: 58cc4479017a6b1e1d3544b144321bb45fbb4359

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a count of side-effect reports for a brand is 56% higher than the number of reports that name it, and nothing says so.
Reported by: our scorecard questions, asked of the published 1.0.1 and of openFDA on December 23, 2026.
Files: crates/biomcp-types/src/adverse_event/faers.rs, crates/biomcp-query/src/adverse_event.rs, crates/biomcp-query/src/count_text.rs, crates/biomcp-query/src/drug.rs, crates/biomcp-query/src/drug/recall.rs, crates/biomcp-query/src/drug/widen.rs, crates/biomcp-query/src/drug/name_pages/fallback.rs, crates/biomcp-adapters/src/raw.rs, crates/biomcp-adapters/src/fda_drug_recall/, site/src/data/source-cautions.md, tests/cases/adverse-event/, tests/cases/drug/, tests/replies/, release/notes.md

## Outcome

When a person asks about a brand, the reply says how many of the records name that brand, and shows recalls that name it first.

## Cause

- **Side-effect reports.** `search adverse-event Injectafer --exact-term` counts 4,740 reports. In 3,045 the reported product says Injectafer. On the other 1,695, FDA's own brand tag says it, but the reported product does not. BioMCP searches both fields and gives one number.
- **Recalls.** `Zantac` widens to every ranitidine name and sorts by date. All 112 recalls are right for ranitidine, but only 12 name Zantac, none of them is among the first ten, and nothing marks them.

## Decisions

- **Reports: keep the count and add the second number.** When they differ, the reply says both, in words, such as "4,740 reports carry this name; in 3,045 it is the product as reported". What `--exact-term` matches does not change.
- **Recalls: records that carry the typed name come first**, then the rest, each part newest first. The total stays 112, and the reply says 12 name Zantac. Pages follow that order without a gap or a repeat.
- **Recall pages (PM, December 23, 2026):** a page number typed by hand may send up to two more requests. The first page, and every page reached from the reply's own next link, stay at one more. Records that carry the typed name come first on every page, each part newest first, with no gap or repeat. BioMCP doesn't read up to 1,000 records to save a request.
- If the second count fails, the reply still gives the first and says the second couldn't be read. It never shows it as zero.

## Keeps

Every search that answers now still answers, with the same total. A brand and its ingredient still give the same total, as `same-question/drug-recall-names` requires. No field is renamed or removed. At most one more request for each search, or two more for a recall page number typed by hand.

## Proof

- Recorded cases for Injectafer and Zantac fail on main and pass here.
- A name whose two numbers agree gets no extra sentence.
- Paging through all 112 Zantac recalls gives each one once, the 12 first.
- A failed second count is said plainly.
- Name every recorded case that changes, and why.

## Where this stands

Builder, December 23, 2026.

- **What changes:** a side-effect report search sends one more count request and says both numbers when they differ. A recall search asks for the records that name the typed drug first, then the rest.
- **What gets deleted:** nothing a caller sees.
- **What proves it:** recorded cases for Injectafer and Zantac that fail on main, plus brands of our own for each step.

openFDA answered the ticket's questions again on December 23, 2026, and nothing had moved: 4,740 and 3,045 Injectafer reports (data of October 28), 112 and 12 Zantac recalls (data of December 16).

### Side-effect reports

Built. Old and new, asked with `--exact-term` unless it says otherwise:

| Asked | openFDA: any name field / as reported | Before | Now adds |
|---|---|---|---|
| Injectafer | 4,740 / 3,045 | total 4,740, nothing more | "3,045 of 4,740 say this name or a longer name." |
| Venofer | 9,808 / 8,210 | total 9,808, nothing more | "8,210 of 9,808 say this name or a longer name." |
| Depakine | 5,826 / 5,826 | total 5,826 | nothing, because the two agree |
| Injectafer with its other names (the default) | 4,773 / 3,045 | total 4,773 and the names searched | "3,045 of 4,773 say the typed name or a longer name." |
| Injectafer, second count fails | 4,740 / no answer | total 4,740 | "How many say this name or a longer name couldn't be read." |

The sentence is shorter than the ticket's example. The longer one took the reply in `serious-any` past its size limit, which stays as it is.

Requests to openFDA: one more for each report search that finds something, none for a search that finds nothing, and none for a suspect-drug search, which counts from the entries it already reads. A later page reuses the stored count.

Left alone: counts by reaction, year or month show no single total, and FDA adds no brand names to device (MAUDE) or vaccine (VAERS) reports.

Existing cases that changed:

- `faers-names-by-default`: the pembrolizumab searches now also say 292 of 704, and 292 of 703 with `--exact-term`. The second one's notice count goes from 2 to 3. One reply added.
- `faers-suspect-cap`: now also checks 70 of 86 and 24 of 34 for Brukinsa, and 10 of 34 for zanubrutinib, all from replies it already held.
- `examples` and `faers-literals-and-cap`: made-up count replies added, equal to their totals. Nothing they expect changed.
- Three tests that count requests exactly (`faers_search.rs`, `faers_names/meddra.rs`, `source_age/empty_openfda.rs`) now expect the one extra count request, and still refuse any other.

Older cases: now recorded. 37 requests, one at a time, on December 23, 2026; openFDA refused none. Each case now checks the real sentence, or shows none where the two numbers agree:

- `brand-generic-parity`: 12 of 15 searches gain the sentence, such as 238,116 of 1,005,351 for Tylenol and 5,231 of 268,631 for Robitussin. Soliqua, Paxlovid and Cobenfy agree and gain none.
- `received-counts`: seven searches, such as 230 of 512 for 2025. `faers-widened-names`, `faers-several-names`, `faers-punctuation`, `faers-names-by-default`, `faers-unfinished-names`: one to three each.
- `faers-drug-role`: 7 of 7, so no sentence.
- `serious-any` and `native-search` held a reply from openFDA's July 30 data, and two datasets' numbers don't compare. Both of their numbers were read again: 35,655 of 95,557 and 37,528 of 108,969. Their totals and first report changed because openFDA's data did, not BioMCP.
- The help page examples hold real second counts; the configuration example's made-up reply has a made-up one, equal to its total.

What was run, all through Relay jobs:

- job 1230, the new cases on the old code: both failed, showing only the total and the dataset date.
- job 3901, on fdb2fadd0: lint, the 7 code rules and all 64 side-effect cases pass.
- job 1231, on an earlier commit: 853 of 855 side-effect, help and protocol tests passed. The two failures were `serious-any`'s size limit, fixed since, and `diagnostic-cdx/first-read-timeout-names-the-wait`, which passed on a rerun (job 1234).

### Recalls

Built, as the PM answered above.

- **First page:** the same request as before gives the total and the newest recalls. One more asks for the recalls that carry the typed name, and they go first. If it fails, the page is what it was before, and the reply says the number couldn't be read. Its next pages keep that order.
- **Next link:** the first page keeps both numbers with the names it already keeps, so a later page asks for its own rows and one count or the other part.
- **Typed page number:** the same, but nothing is kept, so BioMCP may first have to learn how many carry the name.
- **`get drug`** reads recall rows only to find a record, so it keeps one request a page.
- If FDA publishes between two pages, positions can move, as they could before. BioMCP then counts again and places the page by the new numbers.

Old and new, asked with the drug's other names (the default):

| Asked | Carry the name / all | Before: first recalls | Now: first recalls | Now adds |
|---|---|---|---|---|
| Zantac | 12 / 112 | D-0017-2021, D-0016-2021 (neither says Zantac) | D-0534-2020, D-0540-2020 | "12 of 112 recalls mention "Zantac", alone or in a longer name, and come first, so newer ones may follow. Each part is newest initiation date first." |
| Ozempic | 1 / 60 | D-0140-2027, D-0141-2027 | D-0617-2021, D-0140-2027 | "1 of 60 recalls mention "Ozempic", alone or in a longer name, and come first, so newer ones may follow. ..." |
| Trulicity | 3 / 3 | D-0884-2022, D-0883-2022 | the same | nothing, because every recall carries it |
| Zofran | 0 / 24 | D-0246-2026, D-0239-2026 | the same | "0 of 24 recalls mention "Zofran"." and the date order |
| Zantac, second request fails | no answer / 112 | D-0017-2021, D-0016-2021 | the same | "How many recalls mention "Zantac" couldn't be read." and the date order |

Paging, live, with the built program and ten recalls a page. Next links gave all 112 Zantac recalls once, and so did offsets typed by hand, each with an empty store. Both match openFDA's whole list in order, the 12 first.

| Requests to openFDA for each Zantac page | Before | Now |
|---|---|---|
| First page | 1 | 2 |
| Next link | 1 | 2 for pages 2 and 3, then 1: the count is stored for a day |
| Typed offset 10 (still among the 12) | 1 | 2 |
| Typed offsets 20 to 110 | 1 | 3 |
| Typed offset 120, past the end | 2 | 4 |

A search with no drug name, with `--exact-term` or with no other names sends one request, as before. So does one that finds nothing.

Recall cases that changed. Their replies were read again, so that both numbers come from openFDA's December 16 data. No total moved.

- `same-question/drug-recall-names`: Glucophage and metformin still both find 91; Glucophage now also says 3 of 91.
- `same-question/drug-recall-mineral-salt`: still 70 for potassium chloride; now also says 56 of 70.
- `drug/recall-widened-names`: still 91 both ways, and no sentence, since all 91 carry metformin.
- New: `drug/recall-brand-first`, `drug/recall-brand-unread`, and the offset walk `recall-brand-first`.

What was run for recalls and the older cases:

- Job 4765: the three new recall tests failed on the old code (the wrong recalls first, no sentence). On the new code all 184 recall, side-effect, help-example and drug-name tests passed, and lint passed.
- Job 4776: the live figures above. It then stopped before the handoff check. A code rule refused two places that dropped an error without naming it, and the docs check refused machine names in this ticket. Both are fixed.
- Job 4786: the code rules and all 120 recall and drug-name tests passed. The docs check then failed on two tests of the script that picks which cases a change needs: recall code used a number-writing helper kept in the side-effect module, which tied every drug change to side effects. The helper now has its own file, and those 20 script tests pass.
- Job 4799, on dcacca6ec: `make docs-check` passed. In the full handoff check every stage passed (2,180 cases, lint, the code rules, library, script and release tests) but the last, the site build. Two source pages had been edited by hand, and they are generated. Their text now sits in `site/src/data/source-cautions.md`, and the site's generator wrote both pages, changing nothing else.
- After that fix, which touches only the site and this ticket, the repo's own selector asks for the docs tests and the site build. The handover names that job. The full check was not run again.

Not run: the landing gate, which isn't the builder's, and the live check of every case.

### Review

Reviewer, December 24, 2026. The branch's own program was asked live, one request at a time, and checked against openFDA (reports of October 28, recalls of December 16).

- **Sentences reworded.** "Gave this product name" was false: of the 68,107 Diovan reports, 15,709 give no plain Diovan product, only names such as Diovan HCT or Co-Diovan. Both sentences now say only what matched, a name or a longer name. The recall sentence also says that newer recalls may follow the first part. It quotes the name, because a search that finds nothing is tried again with a name nobody typed.
- **A later recall page can fail where 1.0.1 answered.** It can need up to three requests; 1.0.1 needed one. The PM chose the error over a page in the old order, which could repeat or skip a recall unnoticed. The error offers the same call again, and `recall-brand-unread` now checks that.
- **Paging.** Diovan (3 of 138, pages of 20 and 50) and Levoxyl (28 of 200, pages of 25) matched openFDA's whole list in order, by next link and by typed offset. Levoxyl by next link at pages of 10 matched too.
- **Totals.** Ten ordinary searches gave the same totals as the published 1.0.1.
