# 1567 — Cap Compact MCP search_tools names at 2 and add fda-pma supplements to SKILL.md

Status: COMPLETE.
Landed: 90c037bc41119c1edf685eefb0702b732650b5f4

## Problem

Post-optimization trace verification across Compact MCP and CLI runs surfaced two small remaining discovery gaps:

1. **Batch `search_tools(names=[...])` single-reply truncation ceiling:** Allowing up to 5 tool schemas in a single `search_tools(names=[...])` reply lets callers request 3–4 large schemas at once (for example `["trial", "article", "drug", "adverse_event"]` at ~34 KB or `["article", "variant", "study"]` at ~27 KB), exceeding common ~20 KB per-tool reply truncation ceilings in MCP clients. When a client truncates the middle of that reply, schemas in the middle are lost and follow-up calls fail with schema errors. Requests for 1–2 tool schemas (for example `["diagnostic", "trial"]` at ~14.4 KB) fit cleanly without truncation.
2. **CLI `SKILL.md` missing `fda-pma` `supplements` section:** On PMA companion-diagnostic questions, CLI agents called `get diagnostic <PMA> regulatory --supplement SNNN --source fda-pma` from `skills/SKILL.md` without realizing `get diagnostic <PMA> supplements --source fda-pma` lists the PMA's supplements directly.

## Goal

1. Cap Compact MCP `search_tools(names=[...])` at `maxItems: 2` (`MAX_NAMES = 2`) in `crates/biomcp/src/mcp/discovery.rs`:
   - Enforce `1..=2` tool names in both the JSON Schema (`minItems: 1`, `maxItems: 2`) and runtime validation (`selection()`).
   - Update Compact MCP `initialize.instructions`, the `search_tools` description/parameter guidance (keeping compact `tools/list` within its byte budget), and matching reference docs (`docs/reference/mcp-tools.md`, `site/src/content/docs/reference/mcp-server.md`) to instruct callers to load up to two tool schemas per call (e.g. `{"names":["drug","trial"]}`) and make parallel calls when loading more than two.
   - Update existing unit/runner tests (`crates/biomcp/tests/runner/typed_discovery.rs`, `crates/biomcp/tests/runner/protocol.rs`, etc.) to assert that 2 names succeed and 3+ names are rejected with `-32602` (`Invalid params`).
2. Add the `fda-pma` `supplements` section hint to `skills/SKILL.md` (for example `get diagnostic P150047 summary|supplements --source fda-pma`), keeping `skills/SKILL.md` strictly `<= 4,600` bytes without losing existing guidance or breaking `tests/cases/local/skill.yaml` / `crates/biomcp/tests/runner/skill.rs`.
3. Confirm no schema baseline drift (`make schema-release-check` or recut only if any checked-in schema changes; none are expected), ensure strict public-text hygiene, and pass `relay ticket check --fast`.
