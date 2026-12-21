# 1561 — Fix procfs do_exit and PID-reuse race in test_installed_smoke_section.py

Status: COMPLETE.
Landed: c7d9cb40637fcc72a90ee149f8ee281be3c8e615

## Problem

`scripts/test_installed_smoke_section.py::test_cleanup_kills_term_resistant_owned_descendant` failed in `source-checks` during public release rehearsal `49863935358` under parallel `script-tests` load with:

`AssertionError: 'R' not found in {'X', 'Z'}` at `scripts/test_installed_smoke_section.py:75`.

Root cause (linking this failure with earlier tickets `1551` and `1557`):
1. `cleanup(child.pid)` sends `SIGKILL` to the process group and `child.stdout.read()` returns EOF as soon as kernel `do_exit()` runs `exit_files()` — which happens *before* `exit_notify()` transitions the task's `/proc/<pid>/status` `State:` from `R` to `Z`/`X` (or reaps it via PID 1). Reading `/proc/<descendant>/status` once immediately after EOF races that kernel exit window.
2. Under parallel `script-tests`, once PID 1 reaps the killed descendant, Linux can also immediately recycle `descendant`'s PID for an unrelated running process (`State: R`), causing a bare PID-only `/proc/<pid>/status` check to inspect the wrong process.

## Goal

1. Eliminate this repeating race class cleanly in `scripts/test_installed_smoke_section.py`:
   - Bind the descendant check to its process identity (its process group `child.pid` and/or `/proc/<pid>/stat` start time captured before `cleanup()`), so a recycled PID belonging to another process/group is recognized immediately as terminated.
   - Poll briefly (up to a bounded `machine_wait` deadline, e.g. 2 seconds) while the original descendant finishes kernel `do_exit()` (`State: R -> Z/X` or disappears from `/proc`), instead of asserting on a single instant read right after `stdout` EOF.
2. Add focused unit tests in `scripts/test_installed_smoke_section.py` covering:
   - Transient `R` -> `Z` / `FileNotFoundError` transition during kernel `do_exit()`.
   - Recycled PID (different PGID or start time with `State: R`) treated cleanly as terminated.
   - Genuinely still-alive descendant (same PGID and start time remaining `S`/`R` past deadline) still failing with `AssertionError`.
3. Verify `python3 -m unittest scripts/test_installed_smoke_section.py` passes cleanly (including repeated stress runs) and pass `relay ticket check --fast`.
