# 1552 — Speed up release qualification and ticket script-tests

Status: COMPLETE.
Landed: 5084a0dfa747469fc60a6d0f21353efe1cbcf4f8

# Speed up release qualification and ticket script-tests

## Problem

Measured timings on the 1.0 release candidate show two clear bottlenecks where runtime far exceeds the incremental bug-finding value:

1. **GitHub release workflow takes ~2 hours wall clock because of Intel Mac and Windows running all 1,945 platform-independent trials.**
   - Linux x86_64 (`ubuntu-24.04`), Linux arm64 (`ubuntu-24.04-arm`), and Apple Silicon (`macos-15`) already compile and prove the full 1,945-trial suite in 25–42 minutes, and `source-checks` finishes in 37 minutes.
   - `macos-15-intel` takes **1h 48m** and `windows-2022` takes **61m** re-running the exact same 1,945 platform-independent YAML fixtures on slower runners.
2. **`script-tests` takes ~3.5 minutes on every ticket and landing gate because `scripts/test_schema_release.py` copies the workspace to a temporary directory and compiles `biomcp-types` from scratch (~190 seconds).**
   - Even a 1-line Python script change spends 3.6 minutes in `handoff-check` waiting for `test_schema_release.py` to compile Rust, and every Rust landing gate pays ~3 extra minutes even when schemas and release tooling did not change.
3. **Qualification documentation still leaves redundant routine expectations (local cold Linux duplicating GitHub manylinux containers, and mutation testing on an outside-in codebase) ambiguous.**

## Goal

1. **Split installed wheel verification scope in `release/gate.py` and `.github/workflows/release.yml`:**
   - Add an explicit `--installed-scope full|os-smoke` option (default `full`) to `release/gate.py` and record the chosen scope in `report.json` (`install-report.json`).
   - Keep `full` (all 1,945 outside-in trials + full channel matrix) on `ubuntu-24.04` (Linux x86_64), `ubuntu-24.04-arm` (Linux arm64), and `macos-15` (macOS arm64).
   - Use `os-smoke` on `macos-15-intel` and `windows-2022`: still build all native artifacts, verify every applicable distribution channel (`wheel`, `desktop-extension`, `mcp-registry`, `install-script`, `download-install-script`, `homebrew-formula` on macOS, `check_runtime` on Windows), run CLI version/commit/offline-health checks, and run a fast OS-specific installed subset (path handling, permissions/cleanup, SQLite cache, archive/installer extraction, MCP stdio launch, and representative core commands) so both jobs finish in ~25–30 minutes instead of 61–108 minutes.
   - Update `release/test_gate.py` and `release/test_workflow*.py` to verify both scopes and enforce that Linux x86_64, Linux arm64, and macOS arm64 remain on `full`.
2. **Move `scripts/test_schema_release.py` out of `script-tests` into `schema-release-check`:**
   - Run `scripts/test_schema_release.py` as part of `schema-release-check` (and therefore `full-suite`, `source-checks`, and any landing/handoff check whose paths touch schemas, `crates/biomcp-types`, or `release/`).
   - Keep `scripts/test_check_paths.py` enforcing that every `scripts/test_*.py` file is wired into the `Makefile` (updating its target list to recognize both `script-tests` and `schema-release-check`).
   - Confirm Python-only `script-tests` finishes in under 30 seconds.
3. **Update `release/qualification.md`:**
   - Document the `full` vs `os-smoke` platform qualification split.
   - Document that local `BIOMCP_RELEASE_COLD=1` is required for major releases or container-recipe changes (not routine patch releases where GitHub's native manylinux containers already run), and that routine releases rely on outside-in tests and adversarial review rather than `cargo-mutants`.
