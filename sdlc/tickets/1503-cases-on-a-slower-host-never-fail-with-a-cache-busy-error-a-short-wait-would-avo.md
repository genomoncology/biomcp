# 1503 — Cases on a slower host never fail with a cache busy error a short wait would avoid

Status: COMPLETE.
Landed: d02c02364d1445dfc0ad01a9c89eac913ac9ec3e

## Outcome

We know why the case suite returns the local cache `busy` error (`local_error: "busy"`, exit 5) on a slower Linux build host when it passes on the build host, and either BioMCP is fixed or the tests are, whichever the cause calls for. If a real caller on a slow or loaded machine can get `busy` where a short wait would have succeeded, BioMCP is fixed.

## Why

A full landing gate on the slower Linux overflow host failed in `cases` with 98 of 1,806 cases returning `busy`. Earlier gates and focused jobs on that host failed the same way, and the same commit passes on the build host. That host's disk was idle afterwards, so this isn't only disk overload. The cache's lock wait is bounded by the request deadline (`crates/biomcp-fetch/src/cache.rs:474`, `:486`, `:286` uses zero), and the saved-query store waits 5 s (`crates/biomcp-query/src/store/saved/store.rs:167`). A user's machine can be as slow as that host.

## Starts from

The failing gate log (job on the overflow host, 2026-12-12, case list in its output); `crates/biomcp-fetch/src/cache.rs` and `cache/contention.rs`; `tests/runner/cache_contention*`; how the case runner sets each case's cache directory and deadline. Follow `skills/rca.md`: reproduce with a focused job on the overflow host on one failing family, then name the cause with file and line.

## Keeps

The documented `busy` contract where a lock is truly held past the caller's deadline; every check and limit; no test loosened to pass.

## Proof

The root cause written in the ticket's Report with evidence. A case or test that fails before the fix under the slow-host condition (simulated if needed) and passes after; the failing family passes on the overflow host; the fast check.

## Report

### Root cause

Every `busy` came from opening a fresh cache, not from two holders of a lock. Each case's first command creates its own case cache in its own temporary directory (`crates/biomcp-test-support/src/environment.rs`, `crates/biomcp/tests/runner/launch.rs` `globals`), so no two cases or processes share a store; that is why 62 of the gate's failures are step 1 of their case. `Cache::open_with_owners` gave the whole open one five-second wall deadline (`OPEN_WAIT`, `crates/biomcp-fetch/src/cache.rs`). On the overflow host the initialize step's own commit syncs used it all with nothing contended. The WAL step then checked the deadline before its first try (`retry_wal` calling `sql_deadline`, which refuses once the deadline has passed) and returned `busy`, throwing away an open that needed one more step.

Evidence, job 567 on the overflow host at the filing commit, `adverse-event-search` three times with `BIOMCP_SQLITE_DIAGNOSTICS` set: 47 of 90 case runs failed with `busy` (15, 14 and 18), and the diagnostics held 53 records of `{"operation":"open.wal","retries":0,"elapsed_ms":0}` and no SQLite error code at all. In the same job a bare uncontended SQLite create, commit and WAL switch in the job's temporary directory took 0.3 to 15.3 s (median 5.3 s; 12 of 20 over 5 s). During the failing gate (job 554) the host's disk averaged 130 to 390 ms per request with 50 to 240 requests queued and 68 to 90 % busy, and the host was swapping; it was idle only afterwards. The same commits pass on the build host, whose disk does the same open in milliseconds. Earlier jobs 450, 454 and 528 there also failed with `busy` (not re-examined here).

So this is a BioMCP defect (case (a)): a user's first run, or a schema upgrade, on a slow or busy disk (a cloud VM, a network home folder) got `busy` where no lock was held and finishing the open would have succeeded. The host's slowness made it frequent; the wrong error is the product's.

This supersedes the 1456 ruling (Relay question 827), which took these failures for host noise because it assumed `busy` meant a contended lock.

### Fix

The five-second open limit now bounds waiting only (`open_wait` in `crates/biomcp-fetch/src/cache.rs`). Each open step sets SQLite's lock wait to what is left of the limit; once the limit is spent, a step still runs once with no lock wait. `busy` is returned only when SQLite or the setup lock reports a real holder, so a held lock still cannot stretch the open past the limit plus one immediate attempt. The setup lock already tried once before checking the deadline. The request path (`sql_deadline`) is unchanged.

Tests (`crates/biomcp-fetch/src/cache/contention.rs`): `open_whose_wait_was_spent_by_its_own_setup_still_finishes` opens a fresh cache with its wait already spent, the slow-disk condition, and must end in WAL mode (fails before the fix with `Busy`); `open_whose_wait_was_spent_still_refuses_a_held_lock` keeps `busy`, without waiting, for a held writer and for a held setup lock. 0777's assertion that an expired budget must not begin a journal-mode update is reversed on purpose: with the writer still held the update returns `busy` at once, and with no holder it now succeeds (see `sdlc/records/2026-11-09-cache-wal-retry-regression.md`).

### Proof

- Job 571 on the overflow host at `7b64d26ba`: with `cache.rs` put back to its state before the fix, `open_whose_wait_was_spent_by_its_own_setup_still_finishes` failed with `Busy`, and so did 9 of the other 11 cache contention tests at their own `Cache::open_with_owners(...).unwrap()`: the same defect that 1456 saw in library tests on that host. With the fix all 13 passed. Format, the docs check and fetch Clippy passed.
- Same job, `adverse-event-search` three times on the overflow host with diagnostics on: 90 of 90 passed, no diagnostic records, 20 to 25 s a run (60 to 180 s before).
- Same job, the installed eight-process first-open check (`scripts/cache_installed_first_open.py`, debug build): rounds 0 to 8 passed; in round 9 one process held the setup lock for its own setup for 17.3 s and succeeded, and the other seven waited the full 5 s for that lock and returned `busy` (`open.lock`, 4999 ms each). That is a real holder outlasting the open limit, which stays `busy` by the contract, but see the follow-up below. The same round before this fix would have failed all eight.
- Job m5:933 on the build host at `cb0d56254`: the same eight-process first-open check passed all 50 rounds (400 opens), and the fetch cache integration tests passed (50).
- The first fast check (m5:934) failed only at the test-wait audit: the three new zero-wait deadlines needed their recorded reason in `scripts/test_wait_audit.tsv`, now added.

The saved-query store is not affected: `SavedStore::open` (`crates/biomcp-query/src/store/saved/store.rs`) sets SQLite's own five-second lock wait and checks no wall deadline between steps, so its disk work never turns into `busy`; it reports `busy` only when SQLite finds a lock held past that wait.

### Follow-up, not done here

The open's five-second limit on waiting for the setup lock is fixed, not tied to the caller's own budget. When one process's first setup takes 17 s on a slow disk, other processes starting at the same moment still get `busy`. Tying the open's lock wait to the command budget would need the budget to reach `Fetch::open`; that is a larger change for the PM to ticket or decline.

### Related load flake: the reachability probe test (PM request)

`transport::bounded_reachability_probes_share_policy_and_never_cache_data` failed once in fast check m5:921 with `Source(SourceError { source: PubMed, reason: Unavailable, status: None, .. })` and passed on rerun. `status: None` is a connection failure, not a deadline (`DeadlineExceeded`) or an HTTP reply, so no timing bound raced the machine; the test's waits already use `machine_wait`. The cause is the test's local stub (`Stub` in `crates/biomcp-fetch/tests/transport.rs`): it read only the request head, replied and closed. The test's second probe is a POST with a JSON body, which the stub left unread, and closing a socket with unread bytes sends a reset instead of a normal close. When the client read its reply after the reset arrived, as a loaded machine makes more likely, the reset discarded the reply and the probe saw a broken connection. The stub now reads the whole body (its `Content-Length`) before replying, as the shared test server in `tests/support/mod.rs` already does. Test-only; the product's 2 s probe limit and what the test proves are unchanged. The race cannot be forced on demand, so there is no red run; the fast check runs the test.
