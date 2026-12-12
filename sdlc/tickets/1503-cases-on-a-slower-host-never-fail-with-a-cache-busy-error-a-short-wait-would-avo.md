# 1503 — Cases on a slower host never fail with a cache busy error a short wait would avoid

Status: OPEN.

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
