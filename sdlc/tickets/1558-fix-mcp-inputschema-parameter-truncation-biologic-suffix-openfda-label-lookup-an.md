# 1558 — Fix MCP inputSchema parameter truncation, biologic suffix openFDA label lookup, and drugsfda valid_values

Status: COMPLETE.
Landed: dfa50689adf3ff3323f804755ebc77aff5c903be

# Fix MCP inputSchema parameter truncation, biologic suffix openFDA label lookup, and drugsfda valid_values

## Problem

Multi-model MCP evaluations (Gemini 4 Hydrogen, Gemini 4 Neon, and GPT-6.1 Terra) exposed three concrete MCP/tool-contract defects responsible for 20 of 20 failed Gemini calls:

1. **MCP `inputSchema` first-sentence parameter truncation hides critical constraints (16/20 Gemini failures, 6/7 Terra failures):**
   - Truncating parameter descriptions in typed MCP `inputSchema` to the first sentence strips `(gtr only)` from `diagnostic.search.condition` (causing agents to pass `condition` with `fda-cdx`), strips `label-history` requiring `find` and `label_section` (causing 14/20 Gemini failures on `pv-2` and `pv-3b`), and strips binary-halving guidance from `every_version`.
2. **Contradictory `valid_values` on `drugsfda` + `markets` (4/20 Gemini failures) & `label-history` `next.options` mismatch:**
   - Requesting `section: ["approvals", "markets"]` with `source: "drugsfda"` rejects the call while listing `"markets"` inside `error.valid_values` (returning all 11 drug sections instead of `drugsfda`'s supported `["approvals", "label-history"]`).
   - `label-history` `next.options` advertises `section_limit: "<1-200>"` even though `label-history` clamps reads at 10.
3. **Biologic 4-letter FDA suffix causes `openfda-label` `get` to return `absent`:**
   - Nonproprietary names straight from `fda-withdrawn-approvals` with 4-letter FDA biologic suffixes (e.g. `sacituzumab govitecan-hziy`, `belantamab mafodotin-blmf`) return `status: "absent"` on `get drug <name> label --source openfda-label` even though live current labels (`TRODELVY`, `BLENREP`) exist and ChEMBL resolves the base generic name (`sacituzumab govitecan`, `belantamab mafodotin`).

## Goal

1. Preserve the critical constraint text in typed MCP `inputSchema` parameter descriptions (specifically `(gtr only)` on `diagnostic.search.condition`, `label-history` requiring `find` + `label_section`, and binary-halving note on `every_version`) without bloating schemas, and keep MCP descriptions/hints free of CLI-only flags where straightforward.
2. Scope `error.valid_values` for drug sections when `--source drugsfda` is set so unsupported sections like `markets` are never listed as valid for `drugsfda`; align `label-history` `next.options` `section_limit` hint with the real cap.
3. Strip trailing FDA 4-letter lowercase biologic suffixes (`-[a-z]{4}`) as a fallback during `openfda-label` `get drug` resolution so names like `sacituzumab govitecan-hziy` and `belantamab mafodotin-blmf` resolve cleanly to their current labels.
4. Add focused outside-in tests for all three fixes and run `make schema-release-check` + `relay ticket check`.
