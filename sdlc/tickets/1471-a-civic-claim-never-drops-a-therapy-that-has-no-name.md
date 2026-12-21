# 1471 — A CIViC claim never drops a therapy that has no name

Status: COMPLETE.
Landed: bdec9912379dbd5e5420c7e20820db8cfad70828

## Outcome

A CIViC claim whose therapy arrives without a name still shows that therapy in the claim's statement, by its CIViC ID, and never silently drops it.

## Why

Found in the review of ticket 1458: on main, `claim_statement.rs` leaves out a therapy with no name. CIViC normally gives names, but a missing publisher value must never drop data (wave 1 lesson 1; Ian, 2026-12-08: a reply complete for the wrong thing is a bug).

## Starts from

- Starts from: `claim_statement.rs` in the CIViC adapter; the CIViC therapy record and its ID field.

## Keeps

- Keeps: statements for therapies that have names unchanged.

## Proof

- Proof: a synthetic case with a nameless therapy whose statement shows its ID (fails on main); the fast check.

## Report

- Finding: on main a nameless therapy was not dropped from the reply, but only because the missing name was a required field: it marked the whole claim unmapped (no statement, native claim kept). The statement mapping itself would have dropped the therapy silently if it ever got one, and it did drop a disease that CIViC identifies by DOID but leaves unnamed (that disease is then lost, since the native claim is kept only when the statement is not).
- Change: the statement states a therapy CIViC leaves unnamed by its CIViC therapy ID, as the CURIE `civic.tid:N` in both `id` and `label` (the common statement's concept requires a label). A disease with a DOID and no name is stated the same way, by its DOID. Named therapies and diseases are unchanged (named therapies still carry no `id`). A missing therapy name is still listed as a problem (`therapies.name`), but it no longer unmaps the claim, so the reply is `complete`: a CIViC reply is partial only when a claim stays unmapped (`civic_mapping_incomplete`, the rule ticket 1355 set). A therapy with neither name nor ID (the variant route asks CIViC for names only) still leaves the claim native, with a `statement` problem, never dropped.
- Not done: the variant route's CIViC query asks for `therapies{name}` without IDs; adding IDs would change every saved CIViC variant request. Left for a follow-up if wanted.
- Proof: `tests/cases/drug/civic-nameless-therapy.yaml`, a synthetic record from `scripts/civic_evidence_fixtures.py` (public evidence row with a synthetic ID and its therapy and disease names removed). Red on the test-only commit in job 668 (statement missing). Job 671 on the fix: fmt, docs check, adapter clippy and CIViC unit tests passed, and every other CIViC case passed; the new case failed only because it expected `partial`, now corrected to `complete` per the rule above.
- Fast check 673 on the previous tip failed one ratchet: the adapter value audit refuses new `.ok()` drops. The statement mapping now takes the problem list and records a failed ID or label conversion as a problem (`therapies.id`, `disease.doid`) instead of dropping it; no audit allowance was added.
- Review fix: a disease stated by its DOID because CIViC leaves it unnamed now also lists `disease.name` as a problem, like the therapy, so an identifier in a label is never presented as a name the source gave.