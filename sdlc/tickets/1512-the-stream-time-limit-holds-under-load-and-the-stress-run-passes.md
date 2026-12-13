# 1512 — The stream time limit holds under load and the stress run passes

Status: COMPLETE.
Landed: a44ddac2489a8218f45a937cb01912c610ddff3a

## Outcome

The time limit on a sync stops the check of a streamed part within its limit even when the host is heavily loaded, and `make stress` passes.

## Why

The release stress run on main fea1e18 (load average 39) failed `bundle::streamed::a_streamed_part_check_stops_at_the_sync_time_limit` in `crates/biomcp-fetch/tests/bundle/streamed.rs`: "the check ran on past the time limit: 3.877s", with a half-second limit and 30 rows at 100 ms each. The call still returned `deadline-exceeded`, but after about the whole part's work, so the limit may only be checked after the part, not while it streams (ticket 1429's promise). Release qualification needs a passing stress run.

## Starts from

The test above and the streamed-part check in `crates/biomcp-fetch` that it exercises (where the sync time limit is read while rows are emitted).

## Decisions

- PM decision 2026-12-13: first find out whether the limit was missed or the test's margin is too tight under load. If the limit was missed, fix the code; if the margin, make the test measure the limit by what it controls (for example, rows checked after the limit passed) rather than wall time, without widening what it proves.
- Tell the PM which it was before changing code.

## Proof

The test fails before the fix under load (for example, run it repeatedly alongside a CPU-heavy job in one relay-job run) and passes after; then `make stress` once on a guest slot.

## Defers

Nothing.
