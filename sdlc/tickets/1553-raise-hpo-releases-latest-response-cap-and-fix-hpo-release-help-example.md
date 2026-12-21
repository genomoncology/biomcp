# 1553 — Raise HPO releases/latest response cap and fix --hpo-release help example

Status: COMPLETE.
Landed: 5becd4415d19181a94a75a920686bf710ff2d13b

# Raise HPO releases/latest response cap and fix --hpo-release help example

## Problem

1. `crates/biomcp-adapters/src/hpo/release.rs:41` caps the GitHub `releases/latest` response at `128 KiB` (`128 << 10`, 131,072 bytes). The live HPO `v2026-12-09` GitHub release JSON is 146,042 bytes, causing every default `search disease --source hpo` lookup to fail with `too-large` and no actionable byte-size detail.
2. `help search disease` shows `--hpo-release latest` in its example, contradicting `"Omit for latest"` and leading agents to pass `latest` explicitly as a release tag.

## Goal

1. Raise the `releases/latest` fetch cap in `crates/biomcp-adapters/src/hpo/release.rs` from `128 KiB` to `2 MiB` (`2 << 20`), and emit an informative notice on `too-large` (similar to other large-response adapters).
2. Update the `help search disease` `--hpo-release` example to a real release tag (e.g. `v2026-12-09`) consistent with `"Omit for latest"`.
3. Add an outside-in test proving a >128 KiB `releases/latest` payload resolves cleanly without `too-large`.
4. Touch no schemas unless strictly required (verify zero unintended schema diffs).
