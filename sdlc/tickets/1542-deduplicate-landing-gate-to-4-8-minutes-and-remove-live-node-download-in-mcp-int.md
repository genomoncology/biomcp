# 1542 — Deduplicate landing-gate to 4-8 minutes and remove live Node download in mcp-interop

Status: COMPLETE.
Landed: 69e733f1bc133b3ed947b16a3aaba8477ebdcb31

## Outcome

`relay ticket land` (`make landing-gate`) completes in **4–8 minutes** (down from 19–25 minutes) with zero internal stage duplication, cached `site/node_modules`, and `mcp-interop` running on pre-installed/cached Node instead of downloading Node from `nodejs.org` on every landing.

## Why

The 2026-12-15 adversarial testing audit found that `landing-gate` re-runs 9 of 13 stages already run by `handoff-check`, duplicates `check-no-default-features`, `check_docs.py`, `readme/`, `grammar::reference_matches_grammar`, and `checked_in_schemas_match_types`, runs blind `npm ci` on every landing, and downloads `v24.22.3` from live `https://nodejs.org/dist/` in `scripts/mcp_interop.py` (`pre-job` 4m18s).

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15):
  - Eliminate all internal duplicates across `pre-job`, `first-read-check`, `workflow-lint`, `docs-check`, `library-tests`, and `site-build`.
  - Update `scripts/mcp_interop.py` to use pre-installed/cached Node (no live `nodejs.org` downloads in deterministic gates).
  - Cache `site/node_modules` keyed on `site/package-lock.json` and run `site-build` conditionally when site/docs/schema inputs change.
  - Run `landing-gate` in parallel fast hygiene + single build reuse, targeting 4–8 minutes per batched landing.

## Starts from

- `Makefile` (`landing-gate`, `pre-job`, `first-read-check`, `docs-check`, `site-build`)
- `scripts/landing_gate.py`
- `scripts/mcp_interop.py`

## Keeps

Every security, legal, schema-exact, MCP-interop, and outside-in correctness guarantee on `main`.

## Proof

Measured `make landing-gate` completes in <= 8 minutes with zero network calls during `mcp-interop` and zero duplicated stage executions.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
