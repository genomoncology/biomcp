# 1480 — Replay-only cases share one case cache per run

Status: WITHDRAWN.

Reason: Measured saving too small for the added test-isolation logic: folders created per case run fell 31% (16,728 to 11,537), but files deleted fell only 1% (34,650 to 34,337); private case caches must stay per case, so most churn remains. Branch edeb8da kept for reference. The bigger levers are 1481 (run fewer cases per landing) and spreading checks to Linux hosts once 1482 lands.

## Outcome

A run of the case tests creates and deletes far fewer temporary folders: cases that only replay saved replies share one case cache per test process (or per job) instead of each case making and removing its own `biomcp-*/case-cache` folder, while cases that record, write the store or test the cache itself keep their own.

## Why

Relay's diagnosis of the overloaded Mac build machine (2026-12-11) found the case tests make 1,800+ temporary case-cache folders per run, which drives the file-system event daemon and the endpoint security agent to near a full core each. The gate change that reuses the job build cache is done; this is the next largest source of file churn.

## Starts from

The case runner in `crates/biomcp/tests/runner/` (each case's `env.root()` holds its own `case-cache/replay.sqlite`), and the cache tests that rely on that isolation (`cache_contention.rs`, `cache_errors.rs`, `article_pools.rs`). Measure the folder count per run before and after in one job.

## Keeps

Every case stays independent of order: a shared cache must hold only read-only replay data keyed so one case can never see another's writes. Cases that test the cache, locks, errors or recording keep a private cache. No case is skipped or weakened.

## Proof

The folder count per full case run, before and after, measured in a job; all cases pass, including when run in a shuffled order or in parallel.