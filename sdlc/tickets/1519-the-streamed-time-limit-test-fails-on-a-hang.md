# 1519 — The streamed time-limit test fails on a hang

Status: COMPLETE.
Landed: 7ecd9bbeda31b71233f5c15bb3f29e0970a056b0

## Outcome

`bundle::streamed::a_streamed_part_check_stops_at_the_sync_time_limit` in `crates/biomcp-fetch/tests/bundle/streamed.rs` also fails when the whole call takes more than 15 seconds, so a hang in setup or cleanup fails the test instead of stalling the run.

## Why

Ticket 1512 replaced the test's wall-clock bound with a count of rows checked after the limit, which proves the limit. The PM asked for a loose ceiling as well (Relay question 2039); it did not land.

## Proof

The test passes; with a sleep of 20 s injected into the call it fails. One focused job and the fast check.

## Defers

Nothing.
