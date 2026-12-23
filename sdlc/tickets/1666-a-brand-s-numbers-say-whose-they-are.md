# 1666 — A brand's numbers say whose they are

Status: OPEN.

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a count of side-effect reports for a brand is 56% higher than the number of reports that name it, and nothing says so.
Reported by: our scorecard questions, asked of the published 1.0.1 and of openFDA on December 23, 2026.
Files: crates/biomcp-types/src/adverse_event/faers.rs, crates/biomcp-query/src/adverse_event.rs, crates/biomcp-query/src/drug/widen.rs, crates/biomcp-adapters/src/fda_drug_recall/mod.rs, tests/cases/adverse-event/, tests/cases/drug/, tests/replies/, release/notes.md

## Outcome

When a person asks about a brand, the reply says how many of the records name that brand, and shows recalls that name it first.

## Cause

- **Side-effect reports.** `search adverse-event Injectafer --exact-term` counts 4,740 reports. In 3,045 the reported product says Injectafer. On the other 1,695, FDA's own brand tag says it, but the reported product does not. BioMCP searches both fields and gives one number.
- **Recalls.** `Zantac` widens to every ranitidine name and sorts by date. All 112 recalls are right for ranitidine, but only 12 name Zantac, none of them is among the first ten, and nothing marks them.

## Decisions

- **Reports: keep the count and add the second number.** When they differ, the reply says both, in words, such as "4,740 reports carry this name; in 3,045 it is the product as reported". What `--exact-term` matches does not change.
- **Recalls: records that carry the typed name come first**, then the rest, each part newest first. The total stays 112, and the reply says 12 name Zantac. Pages follow that order without a gap or a repeat.
- If the second count fails, the reply still gives the first and says the second couldn't be read. It never shows it as zero.

## Keeps

Every search that answers now still answers, with the same total. A brand and its ingredient still give the same total, as `same-question/drug-recall-names` requires. No field is renamed or removed. At most one more request for each search.

## Proof

- Recorded cases for Injectafer and Zantac fail on main and pass here.
- A name whose two numbers agree gets no extra sentence.
- Paging through all 112 Zantac recalls gives each one once, the 12 first.
- A failed second count is said plainly.
- Name every recorded case that changes, and why.
