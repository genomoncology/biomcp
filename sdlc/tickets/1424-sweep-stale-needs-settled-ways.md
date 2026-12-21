# 1424 — sweep-stale-needs-settled-ways

Status: COMPLETE.
Landed: ffefeecbde9cc40f00cb080a21b46d55ebec6d46

Milestone: 10

## Outcome

The same-question sweep reports an allow-listed group as stale (no longer needed) only when every way in the group settled (`complete` or `absent`) and they agree. A way that failed, was rate-limited or timed out leaves the group unsettled, never stale. The sweep paces requests per source so a full nightly run does not trip PubMed's rate limit, with the pace a setting with a default.

## Why

The 1411 review saw j58023 report `article.search.hydrocortisone` stale because one way hit a PubMed rate limit; run alone, the group still disagreed. A false stale fails the nightly and would push someone to delete a real allow-list entry.

## Proof

- Proof: a sweep unit test where an allow-listed group with one rate-limited way is unsettled, not stale; a nightly-sized live run without rate-limit failures.

## Starts from

- Starts from: `scripts/same_question_sweep.py` and its tests.
