# 1429 — gtr-sync-default-time-limit

Status: COMPLETE.
Landed: 8cba81db632f4e3c1db4f0e08dbd6f62ef24c8c9
Opened as: 2026-12-09. Release-blocking.

Milestone: 10

## Outcome

`biomcp sync gtr` with default settings finishes on an ordinary connection (the GTR download is ~780,000 rows; the 1427 review needed a 3000-second limit where the default stops at 120). Either the sync's default limit fits the download, or the sync resumes across runs and says how far it got. Whichever is chosen, the help text, `docs/` and the first-read offer that suggests `sync gtr` say how long it takes. The sweep's GTR groups settle in the nightly run.

## Why

The 1427 review (j59325): with defaults, GTR gene search cannot be made to work, and the sweep's two GTR groups stay unsettled for that reason.

## Proof

- Proof: a timed `sync gtr` with defaults in a pm job; the nightly sweep settles `diagnostic.gtr.*`; `make landing-gate`.

## Starts from

- Starts from: the sync command's time limit and the GTR first-read offer (`crates/biomcp/tests/runner/first_read/gtr.rs`).
