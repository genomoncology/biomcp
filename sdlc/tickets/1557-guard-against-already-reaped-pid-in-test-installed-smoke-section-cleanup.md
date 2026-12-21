# 1557 — Guard against already-reaped PID in test_installed_smoke_section cleanup

Status: COMPLETE.
Landed: 7b803daf9710af5ec0ecb8cbbdc2830e08b105c5

# Guard against already-reaped PID in test_installed_smoke_section cleanup

## Problem

`scripts/test_installed_smoke_section.py` calls `cleanup(child.pid)` unconditionally in `finally:` blocks even after `child.wait()` has already reaped `child` (both in `test_observer_error_is_recorded_and_stops_owned_child` and `test_cleanup_kills_term_resistant_owned_descendant`).

Once `child.wait()` completes, the OS may immediately recycle `child.pid` (especially under parallel `script-tests`). Calling `os.killpg(child.pid, signal.SIGTERM)` on a recycled or dissolved PGID raises `PermissionError: [Errno 1] Operation not permitted` on macOS or risks signaling an unrelated process.

## Goal

1. Only call `cleanup(child.pid)` and `child.wait(...)` in `finally:` when `child.poll() is None` (i.e. only if the test exited early before reaping `child`).
2. Add a focused test or assertion confirming `finally` does not signal an already-reaped process group.
3. Verify `make script-tests` passes cleanly across repeated runs.
