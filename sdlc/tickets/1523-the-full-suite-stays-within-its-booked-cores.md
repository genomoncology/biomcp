# 1523 — The full suite stays within its booked cores

Status: COMPLETE.
Landed: 6e5a882b9c21181b41e039b28270466c5735cb4a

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

## Report

After review 765 the PM chose whole-job CPU over rolling minutes to measure sustained use on shared hosts. On 2026-12-14 the fixed suite averaged **1.72 cores** and its busiest sampled minute averaged **3.78**. The Linux and macOS runs booked four cores, reused Cargo dependencies and had no added CPU quota.

Booked Make recipes run in series. Cargo, Rust tests, Rayon, Node, Go, help and site examples, and LLVM merge and report workers respect the booking. `RELAY_JOB_CORES` takes precedence over `PM_JOB_CORES`. Smaller caller settings still work. Only synthetic release fixtures scale down cache contention.

### Linux

Job `408` ran `make full-suite` on `2d62046a8`. The job averaged 1.15 cores and peaked at 3.68 over one minute. With only four logical CPUs available, runnable threads exposed the backlog. During the Purple Book sweep, 281 of 300 samples exceeded four runnable threads, averaging 30.17 and peaking at 37.

In `aa7de64ca` the sweep sets its own server to one active call and sends batches of 16. It checks each reply ID exactly once and verifies all expected licences for all 2,312 distinct names and BLA identifiers. The separate article search timeout in `search/drug-names/budget.yaml` also occurred on main in job `410`. Ticket 1525 covers that failure.

### macOS

Job `1239` ran Clippy for both shared runners and `make full-suite` on `aa7de64ca`. Clippy, the first 12 stages and all 1,930 active coverage cases passed. LLVM rejected a corrupt raw profile header during the four-thread merge, so the suite exited 2.

- The kernel recorded 3,606.35 user and 378.36 system CPU seconds for Make and its children over 2,314.52 seconds. The 7,644 process-tree snapshots included live and reaped child CPU. Process exits can race sampling, and the last estimate was 3,979.24 CPU seconds against 3,984.71 from `wait4`.
- Compilation briefly averaged 4.33 cores over ten seconds and 4.06 over 30 seconds. The busiest coverage minute averaged 3.43 cores and the minute ending with the Purple Book sweep averaged 2.87. Host load ranged from 2.27 to 35.04. At peak host load the suite averaged 1.27 cores over the preceding minute.
- The sampler saw all 25 simultaneous searches. A separate check in the same job released eight real processes together against an empty cache. All eight exited zero and created a SQLite cache.

Job `1241` repeated coverage on the same commit with fresh profiles and the same strict merge. It reused the two prerequisites from job `1239`. **1,930 cases passed, two were ignored, none were filtered out and line coverage was 89.22%.** CPU averaged 2.37 cores and peaked at 3.53 over one minute. A corrupt profile also stopped job `1217` before job `1224` passed on fresh profiles. The cause remains unknown.

Jobs `1209` and `1214` exposed booking precedence and GNU Make 3.81 export failures. The worker regression passed after both fixes. The earlier fast check `1226` passed on `41ddbe7db` and focused review `1228` passed on `2d62046a8`.
