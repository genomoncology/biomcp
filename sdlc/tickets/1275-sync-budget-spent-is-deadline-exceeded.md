# 1275 — sync-budget-spent-is-deadline-exceeded

Status: COMPLETE.
Landed: 29479527e0a0b42aa76b5dfa6f3c724eb026b05b

Milestone: 10

## Outcome

A sync or first-read whose time budget runs out reports `deadline-exceeded` with the existing time-limit notice and keeps any finished download; `syncing` is reported only for a sync that is running; a timed-out first read never reports `busy` or exits 5; a failed download reports its real cause.

## Why

Findings F16 (blocks 1.0) and F17 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md), fixed together: `sync gtr` fails with no notice and no way out, and first reads and syncs report the wrong cause (ticket 1256's outcome).

## Evidence

- F16: on a fresh store `search diagnostic --gene BRCA1 --source gtr` fails `deadline-exceeded` and offers `sync gtr`; `sync gtr` then returns `failed`, state `syncing`, reason `syncing`, no notice, no step: 5 of 5 runs for one reviewer, four stores and all three surfaces for another, 132 s on an empty store for the weigher (j50395). With `sync_timeout_seconds` raised it finished in about 160 s (245 MB). `docs/configuration.md` promises `deadline-exceeded` and a notice.
- F16 cause: `crates/biomcp-fetch/src/bundle/download.rs` maps a spent budget to `syncing`; `crates/biomcp/src/command/sync.rs` adds the time-limit notice only for `deadline-exceeded`; a finished download is thrown away when a later step fails.
- F17: `get disease MONDO:0016248 gene-validity --classification refuted` on a store with no GenCC copy returned `partial`, `local_error: busy`, exit 5, GenCC `deadline-exceeded` (j50371); `get gene ODC1 gencc` the same; a fresh `get gene BRAF` with a two-second budget exits 5 on the HGNC path.
- F17: with the publisher unreachable, seven bundles read `state: syncing` beside a notice that the fetch failed; `tests/cases/pathway/wikipathways-missing.yaml` asserts `syncing` for a store with no copy (correct it).
- PM decision (2026-11-30, owner ruling relayed by the coordinator): a sync time limit is a configurable default, not a check. Time one release-build `sync gtr` through `pm job` on the M5 and set GTR's default sync time limit from that measurement with a stated margin; record the measurement and the margin in this ticket; keep the setting documented in `docs/configuration.md` and overridable by `sync_timeout_seconds`. Never raise a limit to make a failing test or check pass.

## Proof

- Proof: Outside-in cases: a sync whose budget is spent returns `deadline-exceeded` with the notice and a next step; a timed-out first read returns no `busy` and no exit 5; a failed download reports its cause, not `syncing`.
- Proof: one release-build timing of `sync gtr` through `pm job`, recorded in this ticket with the chosen default and margin; a fresh-store `sync gtr` at the new default completes.

Release-build timing, job `j50654` on `5cfb34b7c`: a fresh-store `sync gtr` completed in 46.04 seconds (exit 0), publishing 781,366 rows after downloading 244,641,905 bytes. The existing 120-second default leaves 73.96 seconds above the observed total wall time, so retain it and keep `sync_timeout_seconds` as the override.

## Starts from

- Starts from: `crates/biomcp-fetch/src/bundle/download.rs`, `crates/biomcp/src/command/sync.rs`, ticket 1256's first-read path, `tests/cases/pathway/wikipathways-missing.yaml`.

## Keeps

- Keeps: every size limit and every other time limit; the sync time limit stays overridable; hosted mode never suggests an explicit sync.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-fetch/src/bundle/`, `crates/biomcp/src/command/sync.rs`, sync and pathway cases.
