# 1479 — FAERS suspect search reads large candidate reports in pages

Status: COMPLETE.
Landed: dd239b8d8ab04e24ee3ad672555b543ddb6f69f2

## Outcome

A FAERS suspect-role search for a drug whose reports list very many co-drugs (adalimumab is the known case) completes: BioMCP reads the candidate reports in pages small enough to stay under its reply size limit, runs the suspect check, and returns reports or a working date-window advice, instead of failing as too large.

## Why

1475 found that adalimumab's 100 newest candidate reports come to 27 MB in one openFDA reply, over BioMCP's 8 MiB limit (one report alone lists 233 drugs, 3.2 MB). 1475 made the failure name its cause and offer `--drug-role any`, but the suspect-role search itself still cannot run for such drugs, and adalimumab is one of FAERS's most reported drugs.

## Starts from

The FAERS suspect-role candidate fetch in the adverse-event adapter (1472 and 1475 touched it). Fetch candidates in smaller pages (measure the page size against the largest live reports), keep the 100-candidate cap and 1472's window advice, and keep a single report over the limit as a named, explained failure for that report only.

## Keeps

The 8 MiB limit and every other check stay as they are. The request count grows only for searches that need it; measure and state the extra requests.

## Proof

The live adalimumab suspect-role search completes on the branch and fails as too large on main, recorded as a case if its replies fit the saved-reply rules, otherwise checked live in a job, with the reason stated in the ticket.

## Developer notes

- Change: a suspect-role search still asks for the 100 newest candidates in one reply first, so every search whose candidates fit sends exactly the requests it sent before. Only when that reply is over the 8 MiB limit does BioMCP send one `count=receivedate` request for the same selector. Its day counts give the candidate total: above 100, the search gets 1472's too-broad refusal with the newest window that fits, computed from those counts (no candidate pages are read); at or below 100, BioMCP reads the candidates in two halves and splits any page still over the limit in two again. A report over the limit by itself is left unread: the reply is `partial`, an incomplete marker points at `/result/items` with reason `too-large`, and a notice gives its position among the candidates, counted newest first. When no candidate fits even alone, the search fails `too-large` with a notice saying so and no `next` (the any-role step 1475 offered would read the same reports, so it and `AdverseEventSearch::in_any_role` are removed). Every page must report the day-count total and the same dataset date, and the pages together must hold each candidate once; otherwise the search fails as a bad reply. The 8 MiB limit and the 100-candidate cap are unchanged.
- Why halving, not a fixed page size: on 2026-12-11 the 100 newest adalimumab candidates were 27 MB as openFDA sends them (pretty-printed; the largest report 5.5 MB, the second 3.6 MB), so even a page of three can exceed 8 MiB while the average page of 25 fits. Halving needs no guess at report sizes and stops as soon as pages fit.
- Extra requests, measured live (job 731, recorded replies): the undated adalimumab suspect search sends 2 FAERS requests in place of 1 (the over-limit candidate read, then the day counts) and now returns the refusal with the window 2026-09-30 (57 candidates) instead of failing. The advised one-day search sends 8 in place of 1: the over-limit read, the day counts, then pages 0-28, 29-56 (over), 29-42, 43-56 (over), 43-49 and 50-56; it completes with 46 suspect reports. Searches whose candidates fit in one reply send no extra request.
- Wrapper exception added to `wrappers.txt`: `faers/search.rs::Page.unread`, the positions of candidates BioMCP could not read, which BioMCP computes from its own reads; no publisher states them.
- Proof: the CLI and MCP trial `adverse-event-search/faers-suspect-oversize-reads-in-pages` serves five synthetic candidates through the local TLS stub, any page of more than two or holding the fourth over the limit, and checks the exact request order, the three suspect reports and the notice naming position 4 (`partial`). `adverse-event-search/faers-suspect-oversize-names-cause` now serves two candidates each over the limit alone and checks the `too-large` failure, its notice and no `next`. A recorded case was not possible: the first candidate reply is over the limit, and a recording keeps only replies that were read whole, so the live search was checked in jobs instead.
- Jobs: 727 ran both trials and all adverse-event cases green (54) on 06eb49e and both trials red with main's product code (main sends only the one candidate read and fails); its lint caught a test-helper lint and the ratchet a missing wrapper line, fixed in e940654; its live step used the wrong binary path. 730 reran the trials green and the undated live search, then stopped on a shell builtin the build host lacks. 731 on e940654: lint, ratchets and the docs check pass; live branch results above; live main fails both the undated and the one-day search as `too-large`.
- Review: added the trial `adverse-event-search/faers-suspect-oversize-counts-past-cap`, which serves a candidate read over the limit and day counts totalling 130, and checks that no page is read, the reply is `partial` with count 130, and the notice and `next` give the window 2024-01-02 (60 candidates). Before it, 1472's window advice after an over-limit read was checked only live.