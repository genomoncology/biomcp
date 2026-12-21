# 1385 — stress-list-matches-platform

Status: COMPLETE.
Landed: 6a4d156b6a18ec210c7d1a8b6a4d9caa9652be79

Milestone: 10

## Outcome

`make stress` runs to the end on both the M5 (macOS) and Linux. A check that exists only on one platform (`fda-document-text/pdf-read-stopped-at-memory-cap` and the `mcp-hosted/…` trials are compiled only on Linux) is skipped by name on the other, with a line saying so, instead of failing as "selected no tests". A name that matches no test on any platform still fails, so a renamed check can't go silently missing. The development guide says which machine the release's stress run uses.

## Why

The final qualification stress run on the frozen core (j53300, M5) stopped after 91 passed checks with `cases: filter "fda-document-text/pdf-read-stopped-at-memory-cap" selected no tests`, because that trial is `cfg(target_os = "linux")` in `crates/biomcp/tests/runner/pdf_child.rs:40–45` while `scripts/cache_process_load.py:78` lists it unconditionally. The release's one planned stress run (plan, adversarial review finding 16) needs a list that matches the machine it runs on.

## Proof

- Proof: on main, `make stress STRESS_ARGS="--only fda-document-text"` on the M5 fails with "selected no tests"; after the change it skips the Linux-only check with a note and runs the rest.
- Proof: a renamed or misspelled entry still fails on both platforms (a script test).

## Starts from

- Starts from: `scripts/cache_process_load.py:60–110`, `crates/biomcp/tests/runner/pdf_child.rs:30–55`, `crates/biomcp/tests/runner/mod.rs:393`, `Makefile` `stress`.

## Changes

- Changes: the stress list and runner script, its tests, and the development guide's stress line.
