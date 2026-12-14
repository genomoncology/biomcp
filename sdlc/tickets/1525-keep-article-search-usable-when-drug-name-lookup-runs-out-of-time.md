# 1525 — Keep article search usable when drug name lookup runs out of time

Status: COMPLETE.
Landed: 71d805846e98ed77444cf84b7ba2f39b4088c82d

## Outcome

In the recorded two-second search for `Canonical therapy`, the slow name lookup leaves time to search the term as typed. Both trial and article search return the expected record, show MyChem as skipped and report the missing names in a partial answer.

## Why

BioMCP 1.0.0 at `3a00d8ef3` failed step two of `drug-name-search/search/drug-names/budget.yaml` alone under Linux coverage. Article search exited 5 with a local deadline error even though PubMed reported success. The same step in a full run showed only PubMed as incomplete. Trial search passed in both runs.

## Starts from

Trace the time spent in `crates/biomcp-query/src/article/mod.rs`, `drug/search_names.rs` and the fetch deadline and store paths. Distinguish time in the recorded source replies from real work under coverage. Check the earlier timing fixes in 1279, 1335 and 1436 before choosing the smallest fix.

## Keeps

Keep the two-second command, recorded delays, real source states, returned article and trial, and all assertions. Preserve live deadlines and the limit on name expansion. Do not retry, skip, raise a limit or drop coverage.

## Proof

On Linux under the same instrumentation as `scripts/coverage.sh`, run the existing budget case alone and the drug-name-search cases together. Step two returns PMID 99000001 with PubMed successful and MyChem in the incomplete list. Show the cause, check the affected path and run the fast check.
