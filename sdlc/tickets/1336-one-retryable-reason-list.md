# 1336 — one-retryable-reason-list

Status: COMPLETE.
Landed: 22bd95650be0f3dd9c46b9e779700877a9a27c12

Milestone: 10

## Outcome

One function says which source reasons a retry can fix, and the CLI's next steps, the typed MCP steps and `SourceOutcome` all use it, so the same reply offers the same retry on every surface.

## Why

Found in the 1282 review (2026-11-30). 1282 made `Reason::allows_retry` the rule for next steps: a retry can help only for deadline exceeded, rate limited, local quota and unavailable. Two other lists still say otherwise: `SourceOutcome::retryable` (`crates/biomcp-types/src/response/source.rs:79`) and the typed MCP step code (`crates/biomcp/src/mcp/typed/followups.rs:20`) list only deadline exceeded and unavailable. So typed MCP drops a fresh step after a rate limit that the CLI keeps.

## Proof

- Proof: a case where a source is rate limited shows the same fresh step on the CLI and through typed MCP, and fails on the old code; the two older lists are gone or call `Reason::allows_retry`.
- Proof: the trial batch keeps its retry after a busy-cache local error (1282's fix in `trial/get.rs`, commit 26c004f5e, which landed with no test): a test in an allowed test location (`crates/biomcp/tests/ratchets` lists them; 1282's unit test was refused for sitting outside them) fails on the code before 26c004f5e.
- Proof: typed MCP drops an unsupported fresh step (`crates/biomcp/src/mcp/typed/followups.rs`), whose only witness 1282 removed when it changed `mcp-parity/typed-owned-fresh-unavailable` (commit 294f12f50): a case in an allowed test location shows the step dropped, and it fails with that rule removed.

## Starts from

- Starts from: 1282's review (two fixed behaviours left untested), 1282's `Reason::allows_retry` and `next.rs`, `source.rs:79`, `followups.rs:20`.

## Keeps

- Keeps: 1282's rule that permanent reasons get no fresh step; every existing case.

## Defers

- Defers: nothing.

## Depends on

- Depends on: 1282.
