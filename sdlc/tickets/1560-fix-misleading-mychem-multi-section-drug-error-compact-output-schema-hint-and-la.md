# 1560 — Fix misleading mychem multi-section drug error, compact output_schema hint, and label_section naming

Status: COMPLETE.
Landed: b115e4caa41382d1e408b57fad8a72b66919ca8b

## Problem

Post-1558 multi-model MCP evaluations uncovered three small remaining UX/tool-affordance defects:

1. **Misleading `mychem` error on `get drug <NAME> --section label,approvals`:** Requesting `section: ["label", "approvals"]` without specifying `mychem` fails with `{"error":{"source":"mychem","option":"section","valid_values":["xrefs"],"message":"choose one of the source selector values"}}`. Neither `mychem` nor `xrefs` was requested; both `label` and `approvals` are valid sections from different sources (`openfda-label` vs `drugsfda`).
2. **Compact `search_tools` optional `output_schema` parameter triggers voluntary bloat:** Exposing `output_schema: boolean` in compact `search_tools` causes some models to set `"output_schema": true`, re-inflating `drug` schema replies to 25 KB and re-triggering client truncation.
3. **`label-history` `label_section` numeric vs named confusion:** `get drug ... label` accepts numeric section numbers (e.g. `"5"`, `"6"`, `"14"`), whereas `label-history` requires named openFDA snake_case sections (`warnings_and_cautions`, `adverse_reactions`, etc.). Agents repeatedly try numeric section numbers on `label-history` before self-correcting.

## Goal

1. Fix the multi-section drug conflict error so combining incompatible sections without specifying `--source mychem` reports a clear, accurate conflict/valid-source message instead of falsely blaming `mychem` and suggesting `["xrefs"]`.
2. Update compact `search_tools` so models do not voluntarily request `output_schema: true` during normal tool discovery (either omit `output_schema` from the compact `search_tools` public input schema or clearly mark it `"Omit for normal use; set true only for JSON Schema validation"`—preferring whichever keeps `1556`'s contract and tests cleanest while preventing accidental bloat).
3. Clarify `label_section` in help/MCP `inputSchema` (or cleanly map standard FDA section numbers if appropriate—check existing code/contracts first) so callers know `label-history` takes named sections (`warnings_and_cautions`, `adverse_reactions`, etc.), not section numbers.
4. Add focused outside-in CLI + MCP tests for all three fixes and verify schemas/docs/help budgets stay green.
