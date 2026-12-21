# 1348 — audit-project-test-files

Status: COMPLETE.
Landed: f11c5b98bb1c304e74eeb2fbad9a8f288e872873

Milestone: 10

## Outcome

The timing audit checks BioMCP’s own Rust, Python and case files on a clean checkout and on one reused after interoperability tests. It still finds a newly written project test before the author stages it.

## Why

Landing job j52311 failed on timeouts inside an ignored Python environment left by an earlier run; those dependencies have their own timing policies.

## Proof

- Proof: run the timing check with an ignored nested environment containing a fixed timeout. It must pass, then fail on the same unclassified timeout in an ordinary untracked project test. Cover versioned files even when a matching ignore rule exists. The existing audit must still pass on current main.

## Starts from

- Starts from: `scripts/check_test_waits.py::sites` uses recursive filesystem globs. The recorded failure is in `tests/interop/.venv/lib/python3.13/site-packages/`, which Git ignores. The same file-selection code is on main at `9db292c83`.

## Keeps

- Keeps: the existing timing classifications, failures on uncovered project timeouts, and the stale-entry check.

## Defers

- Defers: no change to product timeouts, third-party packages or machine cleanup.

## Changes

- Changes: audit file discovery and its regression tests.
