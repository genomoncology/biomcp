# 1556 — Compact MCP search_tools: omit outputSchema bloat and index full descriptions and sources

Status: COMPLETE.
Landed: 114d977319f5d10c586dbbdc4373eff2580b880b

# Compact MCP search_tools: omit outputSchema bloat and index full descriptions and sources

## Problem

Live evaluations of BioMCP's compact 2-tool MCP catalog (`--tool-mode typed --catalog compact`) exposed two bugs in `crates/biomcp/src/mcp/discovery.rs`:

1. **`search_tools(name=...)` returns full `outputSchema`, blowing past MCP client ~20 KB truncation limits (`crates/biomcp/src/mcp/discovery.rs:113-127`):**
   - On `2025-06-18`+ MCP clients, `search_tools(name="drug")` returns 25,028 bytes (6,257 tokens), of which 17,921 bytes (71.6%) is `outputSchema` vs only 7,290 bytes for `inputSchema`. This triggered client output truncation warnings in 5 of 6 live runs (`drug` 25.0 KB, `article` 18.7 KB, `trial` 14.1 KB, `diagnostic` 12.1 KB). Callers inspecting a tool via `search_tools(name=...)` need `name`, `description`, `inputSchema`, and annotations to call `call_tool` — not a 18 KB `outputSchema`.
2. **`search_tools(query=...)` indexes only the first sentence of `description` (`crates/biomcp/src/mcp/discovery.rs:136-152`):**
   - Line 136 splits `description` at `". "` before extracting `description_terms`, discarding sentence 2, the entire `Sources:` list (e.g. `FDA Withdrawn Cancer Accelerated Approvals`, `Drugs@FDA`, `FDA Potential Safety Signals`, `DailyMed`, `EMA`), and `source` enum values.
   - As a result, `search_tools(query="withdrawn accelerated approval")` returns `{"tools": []}` and `search_tools(query="FDA withdrawn cancer accelerated approvals list")` scores `drug` as 0.

## Goal

1. Omit `outputSchema` from `search_tools(name=...)` responses in `crates/biomcp/src/mcp/discovery.rs` (shrinking `drug` from ~25 KB to ~8.5 KB and keeping every tool schema well under the 20 KB client truncation cliff).
2. Keep the concise display summary returned by `search_tools(query=...)`, while indexing the full `description` (all sentences, including `Sources:`) and `source` enum values when scoring `search_tools(query=...)` matches so queries like `"withdrawn accelerated approval"` and `"FDA withdrawn cancer accelerated approvals list"` rank `drug` first.
3. Add focused outside-in tests covering both fixes (verifying `search_tools(name="drug")` omits `outputSchema` and stays well below 20 KB, and verifying `search_tools(query="withdrawn accelerated approval")` returns `drug`).
4. Confirm zero unintended schema regressions (`make handoff-check` / `relay ticket check`).
