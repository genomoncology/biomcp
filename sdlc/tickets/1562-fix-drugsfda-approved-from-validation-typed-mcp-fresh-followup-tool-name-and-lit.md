# 1562 — Fix drugsfda approved-from validation, typed MCP fresh followup tool name, and litvar query error

Status: COMPLETE.
Landed: bd0d607e148a609393b72299d8d8bb8a7bb1ab1e

## Problem

Full 12-case held-out Round-2 multi-model MCP evaluations on `6759cf819` uncovered zero P0/P1 defects and three small remaining P2 error/followup bugs:

1. **`search drug --source drugsfda --approved-from 2025-01-01` returns FDA Drug Recall `valid_values`:** `crates/biomcp-types/src/drug/search.rs` omits `approved_from` and `approved_to` from `validate_recall`'s non-recall filter check, so combining `--source drugsfda` with `--approved-from` misroutes into the recall validation error and suggests recall flags (`--firm`, `--classification`, `--initiated-from`, ...).
2. **Typed MCP `kind: "fresh"` followups on non-deadline failures emit nonexistent CLI tool `name: "biomcp"`:** `crates/biomcp/src/mcp/typed/followups.rs` still projects `StepKind::Fresh` on non-deadline failures (such as upstream `unavailable` errors) as `{"kind":"fresh","name":"biomcp","arguments":{"args":[...,"--fresh"]}}` even in typed MCP mode where no `biomcp` tool exists.
3. **`search article --source litvar --query ...` names `--variant` as `unsupported_filter`:** Passing `--query` with `--source litvar` reports `option: "--variant", code: "usage.unsupported_filter"`, naming the required flag rather than the unsupported `--query` flag (or missing `--variant`).

## Goal

1. Fix `search drug` filter validation so `--source drugsfda` with `--approved-from` / `--approved-to` works or returns an accurate `drugsfda`-scoped error rather than FDA Drug Recall `valid_values` (check actual `drugsfda` support for `--approved-from` / `--approved-to` first: if `drugsfda` supports approval-date filtering or only `approvals` does, match the real contract cleanly!).
2. Fix typed MCP followup projection in `crates/biomcp/src/mcp/typed/followups.rs` so non-deadline `StepKind::Fresh` followups never emit a nonexistent `"biomcp"` tool name in typed MCP mode (either project to the typed tool/restart call or drop unprojectable CLI-only `--fresh` steps cleanly, matching existing typed MCP parity tests).
3. Fix `search article --source litvar --query ...` validation so it clearly identifies `--query` as unsupported for `litvar` (and/or `--variant` as required for `litvar`) instead of labeling `--variant` as `unsupported_filter`.
4. Add focused outside-in CLI + typed MCP tests for all three fixes and pass `relay ticket check --fast`.
