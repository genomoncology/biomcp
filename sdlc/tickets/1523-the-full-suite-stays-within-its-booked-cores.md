# 1523 — The full suite stays within its booked cores

Status: OPEN.

## Outcome

`make full-suite` and its stages use no more parallel work than the cores the job booked (`RELAY_JOB_CORES`, falling back to `PM_JOB_CORES`), so a 4-core job keeps the host's load near 4.

## Why

On 2026-12-13 the overnight full suite (booked 4 cores) plus the release live check held the 18-core build host at a load of 55-60 for over an hour, with 34 Python processes running at once. A loaded host turns timing checks into false failures and slows every other team's jobs.

## Starts from

The `full-suite` target and its stages in `Makefile`, and the Python and Rust test runners they call (thread and process pool sizes).

## Proof

One full-suite run on a 4-core booking whose sampled host load stays near the booking, recorded in the ticket report; the fast check.

## Defers

Nothing.
