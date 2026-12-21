# 1486 — Every gate check runs under a hidden temp folder

Status: WITHDRAWN.

Reason: Not the cause: Relay moved Linux job roots and temp folders out of hidden paths (questions 1507, 1549), and the remaining overflow-host gate failures come from that host's overloaded disk (question 1526). Main's full gate on the Linux build host passed every stage it reached but ran past the 120-minute limit, so gates stay on the build host.

## Outcome

Every check the landing gate and the fast check run passes on a Linux overflow host whose temporary folder sits under a hidden folder, so the overflow hosts can take core gates and checks again.

## Why

1482 moved the test harness's environments out of hidden folders, and the overflow hosts were put back into `sdlc/relay.json`. The first gate there (job 450, batch 1452 and 1483) then failed in `make value-proof`: `cargo test -p biomcp --test tools -- --other-source-value-proof "$(mktemp -d)"` reported `cell-request-scope: native request count changed`. Main fails the same way on that host (job 454) and passes on the Mac (job m5:776 on 1452's tip), so the cause is the hidden temp folder `mktemp -d` returns there, not the code. The hosts are out of the gate and check again until this is fixed.

## Starts from

- `Makefile:64` (`value-proof`).
- Any other Makefile target, script or test that makes its own temp folder (`mktemp`, `tempfile`, `TMPDIR`) outside `biomcp-test-support`'s environment chooser.

Use the same non-hidden temp root 1482 added (system temp, else `/var/tmp`, else `/tmp`), or have the tools test pick its own root through that chooser. Search the whole gate for other such folders before calling it done.

## Keeps

Product rules about hidden folders stay as they are. No check is skipped on Linux.

## Proof

- The value proof, and a full run of `make handoff-check` and `make landing-gate`, pass in focused jobs on a Linux overflow host. These jobs run under a hidden `TMPDIR`.
- Then restore the overflow aliases in `sdlc/relay.json` (gate: `m5`, `overflow:guest`; check: `m5:builds`, `overflow:guest`, `linux:builds`).
