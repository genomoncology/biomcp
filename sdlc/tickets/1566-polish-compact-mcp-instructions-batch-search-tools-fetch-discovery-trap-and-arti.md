# 1566 — Polish Compact MCP instructions, batch search_tools, fetch discovery trap, and article id alias

Status: COMPLETE.
Landed: 6c2d86b2f3c3ef1db79c250c191f787e6931de02

## Problem

Forensic trace audits across 76 Full and Compact Typed MCP runs exposed four MCP startup, discovery, and tool-schema inefficiencies:

1. **Dead `skill://` pointer & missing entity map in MCP `initialize.instructions`:** Both Full and Compact MCP `initialize.instructions` tell clients to `Load skill://biomcp-research/SKILL.md`, which MCP chat clients without `resources/read` never call (0/76 attempts). Compact MCP also omits a concise entity/source roster and does not state that BioMCP has no general web-fetch tool.
2. **Legacy `fetch` & `saved` bloat / false-positive discovery trap:** `fetch` and `saved` were called `0 / 2,361` times across all 76 runs, add ~13.2 KB of Turn-0 schema in Full MCP, and in Compact MCP `search_tools(query="fetch url web")` matched `fetch`, trapping models into wasted discovery turns thinking BioMCP fetches arbitrary web URLs.
3. **Single-name `search_tools` forces extra Compact discovery turns:** Compact `search_tools` only accepts a single `name: string`, forcing 2–3 sequential calls/turns when an agent already knows it needs `["drug", "trial", "article"]`.
4. **Nested `article` schema inconsistency (`id` vs `pmid`):** All 8 non-fixed MCP schema-validation errors across 2,361 calls occurred on `article`, driven by `article`'s size (12.9 KB, 13 actions), missing `citations`/`references` examples, and `id` vs `pmid` parameter naming inconsistency across sibling actions.

## Goal

1. Update MCP `initialize.instructions` cleanly: replace the unreadable `skill://` pointer with actionable guidance (e.g., `help` / `skill render` when needed), include a tight 1-line entity/source overview for Compact mode, and state plainly that BioMCP queries structured biomedical databases (not arbitrary web URLs).
2. Add batch `names: string[]` support (e.g. up to 5 tool names) to Compact `search_tools` alongside single `name` (keeping the `oneOf` JSON Schema and runtime validation 100% consistent across all combinations and keeping compact `tools/list` under its byte budget).
3. Check existing public MCP contracts/tests for `fetch` and `saved`: remove them from the default typed catalog if permitted by contracts, OR (if public contracts require keeping them) remove web-URL-fetching ambiguity from `fetch`'s description/keywords so `"fetch url web"` never matches `fetch` and keep Compact discovery clean.
4. Accept `id` alongside `pmid` (or align parameter naming cleanly without breaking existing `pmid` callers) on `article` `citations`/`references` and add concise parameter clarity so models stop flattening `article` sub-object fields.
5. Regenerate schemas/docs/RC baseline if needed (`make schema-release-check`), add focused outside-in typed MCP (Full + Compact) tests, and pass `relay ticket check --fast`.
