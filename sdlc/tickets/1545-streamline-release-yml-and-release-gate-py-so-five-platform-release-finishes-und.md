# 1545 — Streamline release.yml and release/gate.py so five-platform release finishes under one hour

Status: COMPLETE.
Landed: ba825618f279cfa836d76eb8c25a260b314249c6

## Outcome

A five-platform `release.yml` run (`rehearsal=true` or `v*` tag push) finishes cleanly in **under one hour** (well inside `timeout-minutes: 180`), without duplicating full 1,930-trial suite runs 6 times per platform on SHA-256-identical binary bytes, while keeping full outside-in suite coverage once per OS plus once inside the Linux runtime container and failing closed on missing macOS Homebrew.

## Why

The 2026-12-15 adversarial review (`P2-1`, High, blocks `v1.0.0` tag push) proved that `.github/workflows/release.yml` is projected to **time out at 220–300 minutes cold** on `qualify (manylinux_2_28_x86_64)` (exceeding its 180-minute hard timeout) because:
1. `release/gate.py` verifies `sha256(binary) == record["binary_sha256"]` and then runs the full `tool-runner --proofs` + `case-runner` (1,931 trials) **6 separate times** per OS (`wheel`, `desktop-extension`, `mcp-registry`, `install-script`, `download-install-script`, `homebrew-formula`) on identical binary bytes (30 full runs across 5 platforms!).
2. `.github/workflows/release.yml` (`CARGO_BUILD_JOBS: '2'`, `RUST_TEST_THREADS: '2'`), `release/linux.sh` (`CARGO_BUILD_JOBS=2`), and `release/smoke.py` (`min(2, BIOMCP_JOB_WORKERS)`) hardcode 2 threads even on 4-core runners.
3. `.github/workflows/release.yml` runs `cargo clean --profile dev` right before `make schema-release-exact`, forcing an extra cold compile of `biomcp-types`.
4. `release/gate.py` silently records `"deferred"` and exits 0 if `brew` is missing locally on macOS (`P2-4 #2`).

## Decisions

- Jarvis/Ian (2026-12-15, Option A): Land this **tooling-only** commit before tagging `v1.0.0` (touch ONLY `release/` and `.github/workflows/release.yml`; ZERO changes under `crates/`, `schemas/`, `site/`, `CHANGELOG.md`, or `CITATION.cff`, so all `aa3b57a7` product/schema/persona evidence remains valid).
- PM decision (2026-12-15):
  1. In `release/gate.py` and `release/smoke.py`: run full `tool-runner --proofs` + `case-runner` **once per OS** on the primary installed channel (`wheel`, plus `container_check.py` still runs the full container check on Linux). On channels 2–6 (`desktop-extension`, `mcp-registry`, `install-script`, `download-install-script`, `homebrew-formula`), keep every channel-specific proof — `candidate-bytes` SHA-256 verification against the qualified candidate, `check_runtime` linkage/deps check, `cli_checks` (`version --verbose`, `help`, offline `health`), `mcp_probe` (stdio initialize + `tools/list`), `cache_first_opens`, and manifest/tool parity — without re-running all 1,931 identical offline trials 5 extra times on byte-identical binaries. Record the verification mode clearly in `report.json` (`"result": "pass"`).
  2. Fail closed in `release/gate.py` on macOS if `brew` is missing (no silent `"deferred"` exit 0).
  3. Raise hardcoded 2-thread throttles to honor `BIOMCP_JOB_WORKERS` / 4 cores in `release/smoke.py`, `release/linux.sh`, and `.github/workflows/release.yml` (default `CARGO_BUILD_JOBS: '4'`, `RUST_TEST_THREADS: '4'`, `BIOMCP_JOB_WORKERS: '4'`, while keeping `container_check.py` / `release/linux.sh` within runner cores).
  4. In `.github/workflows/release.yml`: move `cargo clean --profile dev` AFTER `make schema-release-exact` (or run `make schema-release-exact` inside the Linux source-checks step before `cargo clean --profile dev`), and split `source-checks` (`fmt`, `lint`, `test`, `docs-check`, `plain-cli-build`, `mcp-interop`, `schema-release-exact`) into its own parallel job alongside the 5-platform `qualify` matrix if clean and verified by `release/test_workflow*.py` + `actionlint`! (If splitting into a separate job breaks too many workflow-contract tests, running `schema-release-exact` before `cargo clean --profile dev` in the existing step is acceptable — check `release/test_workflow_contracts.py`!)
  5. Update `release/test_gate.py`, `release/test_linux.py`, `release/test_workflow*.py` (and any affected tests in `release/`) to assert: (a) channel 1 (`wheel`) runs full `case-runner` + `tool-proofs`, (b) channels 2–6 still prove `candidate-bytes` SHA-256 + runtime + CLI + MCP + manifest parity, (c) macOS missing `brew` fails closed, and (d) `actionlint` passes on `.github/workflows/release.yml`.

## Starts from

- `release/gate.py`
- `release/smoke.py`
- `release/linux.sh`
- `.github/workflows/release.yml`
- `release/test_gate.py`, `release/test_linux.py`, `release/test_workflow.py`, `release/test_workflow_contracts.py`

## Keeps

Zero diff under `crates/`, `schemas/`, `site/`, `CHANGELOG.md`, `CITATION.cff`, `Cargo.toml`, `Cargo.lock`, `deny.toml`; full offline test suite runs once on every platform's installed wheel AND inside the Linux container; `tagged-merge`, `check_installer.py`, secret scan, attestations, and channel publication rules remain strictly enforced.

## Proof

1. `git diff origin/main..HEAD --stat` touches ONLY `release/` and `.github/workflows/release.yml` (plus ticket file if needed).
2. `python3 -m unittest discover -s release -p 'test_*.py'` and `actionlint` pass cleanly.
3. `sh scripts/check_release_channels.sh` passes.
4. `scripts/check_docs.py` (`internal_names`) and `relay ticket check` (`make handoff-check`) pass on the pushed branch.

## Defers

Running one GitHub Actions `release.yml` rehearsal (`rehearsal=true`) on the landed commit follows immediately after this ticket lands.
