# 1339 — hosted-help-excluded-sources-once

Status: COMPLETE.
Landed: 62795e01087830c0c12f152c82f8096ef5d3750b

Milestone: 10

## Outcome

A hosted help request computes its excluded-source set once and reuses it for every example it checks, so a help page's cost no longer grows with repeated per-example work.

## Why

Found in the 1329 review (2026-12-01). 1329 removed the example checks that made hosted `help relations` run past the client's read limit. `next_allowed` (`crates/biomcp/src/mcp/hosted.rs:430-442`) still recomputes the excluded-source set for every example it checks, so help pages with many examples still pay that cost on each request. It is the same kind of repeated work that caused 1329.

## Proof

- Proof: every hosted help reply is byte-identical before and after (the `mcp-hosted/` cases pass unchanged); the set is computed once per request in the code.

## Starts from

- Starts from: `crates/biomcp/src/mcp/hosted.rs` (`next_allowed`, and the filters 1329 moved to lines 48-50).

## Keeps

- Keeps: every example check and source filter; the test client's read limit.

## Defers

- Defers: nothing.
