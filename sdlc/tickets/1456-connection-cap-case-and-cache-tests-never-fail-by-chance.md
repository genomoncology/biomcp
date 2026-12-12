# 1456 — Connection-cap case and cache tests never fail by chance

Status: COMPLETE.
Landed: a7bf9e373bf7ce75e58af377e9380630622c0cc7

## Outcome

The hosted MCP connection-cap case and the library tests that read the reply cache pass every time on a loaded build machine, so a fast check or landing gate never fails on them by chance.

## Why

Two failures unrelated to the ticket under test on 2026-12-10, reported by the 1449 developer (Relay question 720): (1) `mcp-http/framing-resource-deadlines-and-shutdown` failed once with "fifth connection escaped connection cap" in fast check m5:407 and passed in m5:393 and m5:417 on near-identical code; (2) a focused run on another build host hit `Cache(Busy)` in about 11 adapter and types library tests, which passed on m5:405. A flaky check costs every team a rerun (`skills/throughput.md`).

## Starts from

- Starts from: the case's harness and how it opens and counts connections against the cap (timing, a connection still closing when the fifth opens); how library tests choose the reply cache path and whether parallel tests share one SQLite file; the job logs m5:407 and m5:405.

## Keeps

- Keeps: the connection cap and every deadline; what the case proves; the cache's locking behaviour in the product.

## Proof

- Proof: the cause of each failure named; the case run 50 times under load (four in parallel on a build host) with no failure; the cache tests run 20 times with full test threads with no Cache(Busy); the fast check.

## Report

### Connection cap (fixed)

Cause: the configured-capacity check holds two tool calls and two unfinished headers, then expects a fifth connection to be refused. The server ends an unfinished header `wire::READ_BUDGET` (2 s) after its worker starts and frees that slot. The check had to get from opening the first header, through a 200 probe that returns the whole tools list, to the fifth connection within those 2 s; on a loaded machine (m5:407) it sometimes did not, so the fifth connection rightly found a free slot. Not a product race: the server drops a connection's permit before closing its socket, and the client reads each reply to end of stream, so a finished probe's slot is always free before the next connect.

Fix: the capacity checks moved to `crates/biomcp/tests/runner/http_busy.rs`. Each attempt notes when it opened the held tool calls and the first held header, taken before connecting. A failed attempt runs again (at most three attempts) only when a held connection's own server deadline (2 s header, 20 s hosted call) could have ended by then; a failure before that is final. The cap and every deadline are unchanged.

Proof: blue:164 ran the case 50 times, four at once, beside a cache-test loop: 50 of 50 passed, each in 19 to 34 s.

### Cache(Busy) on a loaded host (not a BioMCP defect; no code change)

Three failures, all on the overflow host's guest slot: job 263 (11 adapter replay tests, `Error: Cache(Busy)`), and jobs 295 and 303 (the docs check's `schema-discovery/help-examples`, `local_error: busy` on different examples each time). None is two processes sharing a cache: each adapter test opens its own private temporary cache, and each help page runs in its own fresh home and case cache with its examples in order. A fresh cache's open has a fixed 5 s wall deadline (`OPEN_WAIT` in `crates/biomcp-fetch/src/cache.rs`) covering its setup steps; when the disk is slow the setup's syncs outlast it, and the next step's deadline check returns Busy with nothing contended.

The host's sysstat for those windows: 12:30 to 12:40 (job 263) iowait 15 to 22 %, disk queue 98 to 131, average wait 199 to 270 ms, swap 49 to 52 % used, beside a memory-heavy job retried after an out-of-memory kill; 14:00 to 15:40 (jobs 295 and 303) iowait 9 to 47 %, queue 65 to 213, average wait 179 to 454 ms, swap 46 to 53 % used. The same tests passed on the other build hosts (m5:405 for the adapter tests).

PM ruling (Relay question 827): the cause is the host, not BioMCP. The 5 s open deadline is right for the product, and test-only durability settings would stop the tests exercising the real cache, so no change was made; a test-setup retry tried on this branch was reverted. Relay is to stop placing jobs on a swapping host and to put that host last in every spill list. If Busy appears again on a loaded host, check its sysstat (`sar -u -d -S` for the window) before suspecting the cache.

Superseded by ticket 1503: the Busy above was reported with no lock held, so the wrong error was BioMCP's, not only the host's. The open's five seconds now bound waiting only, and a step whose wait its own disk work spent still runs once (see 1503's Report and `sdlc/records/2026-11-09-cache-wal-retry-regression.md`).
