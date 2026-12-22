# 1631 — Health shows it is working and reports only real failures

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer waited 16 seconds with no sign of progress, and sources that were never asked are reported as failed.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 7. The false failures were seen in three runs of 1.0.0 that checked it.
Found in: 1.0.0.
Files: crates/biomcp-query/src/health.rs, crates/biomcp-query/tests/health.rs, crates/biomcp/src/command/maintenance.rs, crates/biomcp/src/output.rs, crates/biomcp/tests/runner/configuration.rs, release/notes.md

## Outcome

On a terminal, `biomcp health` says at once that it is checking and how long that can take. It says a source failed only when it asked that source and got no good answer.

## Evidence

Released 1.0.0, 2026-12-21, no keys: in each of three listed runs, `fda-safety-signals` and `fda-withdrawn-approvals` came back `failed`, `deadline-exceeded`, with `latency_ms: 0`. A run on a terminal took 20 seconds and printed nothing until the end.

A first gene lookup on a terminal does print "First-time download of hgnc." (`crates/biomcp/src/output.rs`), so that part of the newcomer test did not hold there.

## Likely cause, to confirm

`run` in `crates/biomcp-query/src/health.rs` gives all sources one shared deadline, 20 seconds by default. Sources that wait their turn, for instance behind another request to the same publisher, reach it before they are asked.

## Decisions

- PM decision 2026-12-21: find what those two wait for first. If each can be asked in time, do that.
- Print the progress line to standard error, only on a terminal, the way the first-time download line does.
- A source still not asked when time runs out is reported as not checked, never as failed, with a hint to raise the limit. **Use the existing `skipped` state. Add no new status.**

## Keeps

A source asked and too slow still reports `deadline-exceeded` with its real time (`health_budget` in `crates/biomcp/tests/runner/configuration.rs`).

`clingen` also failed in every run, as `rejected` after about 4 seconds. That is a real answer, so it is outside this ticket. Check it, and file it separately if BioMCP sends a bad request.

## Proof

- A replay where one publisher's queue uses the whole limit reports the waiting source as `skipped`. It reports `failed` today.
- On a terminal, the line appears within a second. With output captured, standard error stays empty.
- Three live runs with no keys show no `failed` source with `latency_ms: 0`.
