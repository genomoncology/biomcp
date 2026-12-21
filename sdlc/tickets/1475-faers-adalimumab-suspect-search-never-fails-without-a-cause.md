# 1475 — FAERS adalimumab suspect search never fails without a cause

Status: COMPLETE.
Landed: 375184e43d1beafb42eda3e3a2e0ad967b227449

## Outcome

An undated FAERS suspect-role search for adalimumab (`biomcp search adverse-event adalimumab --drug-role suspect`) returns reports or a clear, actionable problem, never a bare `failed` status with no count, no problem and no next step.

## Why

The 1472 reviewer's live job (m5:660, on 1472's tip 329714d) ran the same suspect-role search for several large drugs. Dupilumab, semaglutide, vemurafenib and pembrolizumab completed or advised a working window; adalimumab came back `status failed count None` with only the one-query notice, no problem entry and no next step. The failure happens before 1472's window code runs, so it predates 1472.

## Starts from

Reproduce in one focused job on main: the command above with `--json`, printing the full reply including problems. Find where the FAERS adapter turns the upstream response into `failed` without a problem (likely an upstream error, timeout or oversize body on a drug with very many reports and brand names). A failure must name its cause and the next step, as the other source failures do.

## Keeps

Errors stay distinct from empty results. No check, limit or timeout is loosened to make the case pass.

## Proof

A live case for the adalimumab suspect-role search that fails on main (bare failure) and passes on the branch (reports, an advised window, or a named problem with a next step).

## Developer notes

- Cause: an oversize reply from openFDA, not BioMCP's name widening and not a timeout. The suspect-role check fetches up to 100 whole candidate reports in one request, and openFDA sends each report with every drug entry it lists. For adalimumab the newest 100 candidates measured 27 MB on 2026-12-11 (one report lists 233 drugs and is 3.2 MB alone), over BioMCP's 8 MiB reply limit, so the read stopped with reason `too-large`. Even the newest single receipt day (57 candidates) is over the limit, so no receipt-date window can be advised with confidence. Name widening added only `D2E7` and `Humira`.
- Before: on main the reply was `status: failed`, FAERS `reason: too-large`, only the drug-name notice, no guidance and no `next`. Job 229 showed this live for a one-day adalimumab suspect search, though its script picked up a stale cached binary. Job 686's red step (main's product code with the new trial) shows the same bare reply through the stub.
- Fix: a FAERS report search whose reply is too large now explains why on the FAERS row. A suspect-role search also says the role check cannot run on candidates that large, says a narrower window may fit, and `next` offers the same search with `--drug-role any` (restarted, so no stale name snapshot). An any-role search says to ask for fewer reports with `--limit`, with no `next`. The reply stays `failed` with reason `too-large`; the 100-candidate check and the 8 MiB limit are unchanged.
- Not done, possible follow-up: reading the candidates in several smaller pages would let the role check run for drugs like adalimumab, but costs more requests and still fails when one report alone is over the limit.
- Proof: the CLI and MCP trial `adverse-event-search/faers-suspect-oversize-names-cause` serves a synthetic candidate reply just over 8 MiB through the local TLS stub and checks the reason, the notice and the any-role `next`. A live replayed case was not possible, because the reply is larger than a recording may hold. - Job 686 on 063670d: the trial and all 52 `adverse-event` case-runner trials pass; with main's product code restored the trial fails (`no FAERS notices`); fmt and lint pass. Live on the branch, `search adverse-event adalimumab --drug-role suspect` returned `failed`, `too-large`, the notice and `next` = `search adverse-event adalimumab --drug-role any` (exit 4). Job 229 had already shown the any-role search completing live. The structure ratchet failed because the new call changed the context key of an existing audited site in `search`; the call now sits after the page block, so the audit file is unchanged.
- Jobs: 228 used the retired `--json` flag and showed nothing (my mistake). 229 reproduced live. 686 ran red, green, lint and live checks.

## Reviewer notes

- The suspect-role notice now says plainly that a `--drug-role any` search also counts reports where the drug was not a suspect, so the offered step is never read as suspect-role results.
- An any-role page over the limit now gets a runnable `next`: the same search at the same offset with half the `--limit` (paging context dropped, as the any-role restart does). A page of one report says that report alone is over the limit and offers no step, instead of advising a smaller `--limit` that cannot exist. The trial `adverse-event-search/faers-any-role-oversize-offers-smaller-page` covers both through the CLI and MCP.