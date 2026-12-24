# 1668 — The nightly check knows that a disease name now opens

Status: COMPLETE.
Landed: 86b24257a54a12364c32c59f0f9cd3e7c110c300

Kind: bug.
Milestone: 1.0.2.
Worth: B, because the nightly live check fails every night until this is fixed, which hides real faults, and the release checks run the same comparison.
Reported by: the nightly live check, December 24, 2026, at main d2f9dc272: 20 of 396 groups fail.
Files: tests/same-question-sweep.json, tests/same-question-known.json, scripts/same_question_sweep.py, scripts/same_question_compare.py and their tests

## Outcome

The nightly check of questions that mean the same thing knows what BioMCP does with a disease name now, and still catches a wrong answer.

## Cause

`tests/same-question-sweep.json` lists disease names under "refused", with the reason 1.0.1 refused them. Since 1665, a name that is one MONDO disease's label opens that disease, and another name is offered with a command. A listed way that answers fails its group, so 19 disease groups fail. The change in 1665 was right and its ticket should have updated this file.

The twentieth group, `variant.get.brca1-185delag`, is not a fault: MyVariant.info took longer than its 15 seconds, and BioMCP answered from ClinVar and said so. The check calls that a disagreement. Asked again that morning, 1.0.1 gave its usual reply.

## Decisions

- Each of the 19 groups is judged again, one by one. A name that opens a disease must open the group's own disease. A name that is offered must offer the group's own disease, and the check reads the offer: an offer of another disease fails.
- A way that finds nothing, such as "Crohns disease" without its apostrophe, stays listed with its reason.
- A group in which a source timed out, and whose ways then disagree, is unsettled, not failed. The rule must not hide a real disagreement: it applies only when the reply itself says that a source failed or ran out of time.
- No group is dropped, and no name is moved to the allow list to make the check pass, with one exception: `disease.get.aml` is listed under 1669, a real fault with its own open ticket, and the release run fails while it is there. Whoever builds 1669 takes the group off the list.
- "HNPCC" moves from the Lynch syndrome group to its own, `disease.get.hnpcc`. MONDO's note on MONDO:0005835 says it keeps HNPCC (MONDO:0018630) and Lynch syndrome as two entities.
- Nothing in the product changes. If a group shows a wrong answer, that is a new bug: tell the PM.

## Proof

- The saved replies of the failed run, judged by the new file: 18 groups agree, `disease.get.aml` is listed under 1669 and the BRCA1 group is unsettled.
- A planted wrong offer, a planted wrong disease and a planted disagreement with no failed source each fail.
- One live run of the 20 groups and the new HNPCC group only.

## Where this stands

Built and run live. The handoff check runs on the last commit, and the handover quotes its result.

- **Changes:** the check reads the disease a reply offers from the reply's own next steps, on the command line and over MCP. The sweep file expects names to open or offer their disease. A group whose ways differ only from one that says a source failed is unsettled, when agreement with other ways still links them all (see the review below).
- **Deleted:** the 43 "refused" entries for disease names and for prevalence by MONDO ID; "Crohns disease" is now under "absent". The MeSH, NCIt, UMLS, EFO and ICD-10 refusals stay, because BioMCP still refuses those.
- **Proof:** the saved replies, planted faults, the script tests and one live run.

### How each group was judged

| Groups | Verdict on the saved replies |
|---|---|
| `disease.get.` melanoma, nsclc, cml, cf, als, hodgkin, gbm, t2d, mi, dmd, down | Agree. Each name opens or offers the group's own disease. |
| `disease.get.crohn` | Agrees. "Crohns disease" finds nothing and is listed under "absent" with its reason. |
| `disease.get.lynch` | Agrees on its two ways. "HNPCC" is now its own group. |
| `disease.genes`, `disease.genes.als`, `disease.phenotypes.crohn` | Agree. The offer is compared with the disease the total was asked for. |
| `disease.prevalence.cf`, `disease.prevalence.dmd` | Agree. They now compare the Orphanet record as well as the total, because every total is 1 and another disease's could be too. |
| `disease.get.aml` | Known, 1669. "acute myeloid leukaemia" offers only MONDO:0015667. |
| `variant.get.brca1-185delag` | Unsettled. MyVariant.info ran out of time in one way. |

- **"absent" is a list of its own.** A way listed as refused that starts to find nothing still fails, and so does the reverse.
- **An offer passes when the group's disease is one of those offered.** "Trisomy 21" offers two diseases, and Down syndrome is one.
- **One group outside the 20 reads better:** `phenotype.get.seizure-alt` was only half compared. Its second way offers HP:0001250, and that is now checked and agrees. No other verdict changed.
- **The saved replies can't show the whole new file passing.** They hold no reply for MONDO:0018630, and three ways where the Lynch group now has two. The live run covers both.

### The live run

Job m5:4905, December 24, 2026, on a81a3b5e1: the 20 groups and `disease.get.hnpcc`, 84 questions asked one at a time. No source failed or refused. Twenty groups agree, BRCA1 185delAG among them, and `disease.get.aml` is listed under 1669.

### What it needs before landing

`scripts/check_paths.py` has no rule for `tests/same-question-sweep.json` or its allow list, so a change to either runs every check, Rust included. Only the sweep and the script tests read them. A rule would save that run; this ticket doesn't add one.

### Planted faults

Each was put into the saved replies alone, and each failed its group: another disease offered on the command line, over MCP and in a total group; another disease opened; another disease's prevalence with the same total; the BRCA1 reply with its failed source removed; and a different variant in a BRCA1 way that had no failed source.

### Review

As first built, any wrong record passed as unsettled when an unrelated source had failed beside it: Crohn disease opened for "melanoma", with one failed source added, no longer failed its group. The old check caught it. Now a failed source excuses a difference only while agreement with other ways still links every way in the group, as in BRCA1 185delAG. A way that agrees with none of the others fails, and so does a group of two ways that differ, as before this ticket. The verdicts on the saved replies did not change.
