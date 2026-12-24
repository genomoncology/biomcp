# 1668 — The nightly check knows that a disease name now opens

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: B, because the nightly live check fails every night until this is fixed, which hides real faults, and the release checks run the same comparison.
Reported by: the nightly live check, December 24, 2026, at main d2f9dc272: 20 of 396 groups fail.
Files: tests/same-question-sweep.json, scripts/same_question_sweep.py, scripts/same_question_compare.py and their tests

## Outcome

The nightly check of questions that mean the same thing knows what BioMCP does with a disease name now, and still catches a wrong answer.

## Cause

`tests/same-question-sweep.json` lists disease names under "refused", with the reason 1.0.1 refused them. Since 1665, a name that is one MONDO disease's label opens that disease, and another name is offered with a command. A listed way that answers fails its group, so 19 disease groups fail. The change in 1665 was right and its ticket should have updated this file.

The twentieth group, `variant.get.brca1-185delag`, is not a fault: MyVariant.info took longer than its 15 seconds, and BioMCP answered from ClinVar and said so. The check calls that a disagreement. Asked again an hour later, 1.0.1 gave its usual reply.

## Decisions

- Each of the 19 groups is judged again, one by one. A name that opens a disease must open the group's own disease. A name that is offered must offer the group's own disease, and the check reads the offer: an offer of another disease fails.
- A way that finds nothing, such as "Crohns disease" without its apostrophe, stays listed with its reason.
- A group in which a source timed out, and whose ways then disagree, is unsettled, not failed. The rule must not hide a real disagreement: it applies only when the reply itself says that a source failed or ran out of time.
- No group is dropped, and no name is moved to the allow list to make the check pass.
- Nothing in the product changes. If a group shows a wrong answer, that is a new bug: tell the PM.

## Proof

- The saved replies of the failed run, judged by the new file: the 19 groups agree and the BRCA1 group is unsettled.
- A planted wrong offer, a planted wrong disease and a planted disagreement with no failed source each fail.
- One live run of the 20 groups only.
