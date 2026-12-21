# 1564 — Add trial results filtering, deduplicate gnomAD population problems, and cap next and abstract payload bloat

Status: COMPLETE.
Landed: 77d5e010fd5286fe0e9589271ed6013c48cfda2e

## Problem

Forensic trace audits across 100 multi-model CLI and MCP runs exposed three payload/filter defects responsible for **76% (48 of 63)** of all client-truncated replies (>20.5 KB):

1. **`get trial ... results` has no `--find` and no record-type filter (20/63 truncations, 32%):** Even `--limit 10` returns ~31.9 KB and `--limit 200` returns up to 43.3 KB, slicing MedDRA adverse-event tables in half and forcing repeated truncated lookups or raw ClinicalTrials.gov bypasses.
2. **`variant population --detail` emits up to 245 repeated `problems[]` entries (25 KB) on a ~1.9 KB result (13/63 truncations, 21%):** Repeated `{"source":"gnomad","record":"hgdp:...","field":"population_group","code":"value.unknown"}` entries bury the actual result and push every call over 20.5 KB even when `--fields` is specified.
3. **Unbounded `next[]` and `article.get` `abstract_parts` bloat:**
   - `next[]` accounts for 7.4% of all reply bytes; `kind: "save"` emits hundreds of entries over MCP where save is unused/unavailable in hosted mode, and unbounded per-row `kind: "disambiguate"` emits 52–66 entries (~6.4–7.9 KB) on a single call, pushing otherwise-valid replies over 20.5 KB.
   - `get article` with multiple PMIDs can return >65 KB when one conference-proceedings record has a massive abstract, truncating the entire reply and silently wiping out sibling PMIDs.

## Goal

1. Add `--find TEXT` and a record-type filter (e.g., `--record` / MCP `record` selecting `outcome`, `serious-event`, `other-event`, `event-group`, or matching the existing `trial results` structure cleanly) to `get trial ... results` so callers can retrieve targeted adverse-event or outcome subsets cleanly under 18 KB.
2. Deduplicate/aggregate repeated `problems[]` entries on `variant population` (preserving the distinct warning/count without emitting 245 near-identical problem objects totaling 25 KB).
3. Trim `next[]` bloat cleanly: omit `kind: "save"` followups where inappropriate in MCP (check existing MCP parity/hosted tests and contracts first) and cap per-row `kind: "disambiguate"` entries to a small bounded count (e.g., top 3–5).
4. Bound `article.get` `abstract_parts` (or per-item abstract projection on multi-article / card replies) with a clean truncation notice + `article text` / full-abstract pointer so one giant 66 KB abstract never blows the reply budget or wipes out batch siblings.
5. Regenerate schemas/docs/RC baseline if schemas change (`make schema-release-check`), add focused outside-in CLI + typed MCP tests for all four improvements, and pass `relay ticket check --fast`.
