# 1430 — same-question-notices

Status: COMPLETE.
Landed: bdb6f770792e3cd75a020d4291b602465aff0aca
Opened as: 2026-12-09. Release-blocking.

Milestone: 10

## Outcome

Where a source's own matching makes the same question asked two ways differ, the reply says so and names the stable alternative (finding S5 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`, remainder after 1417, 1423, 1426 and 1427):

- `search diagnostic --source fda-cdx --biomarker PDL1` / `CD274` (0) against `PD-L1` (15): when the biomarker is a gene symbol or alias (1421 rule) or finds nothing, the reply notes that the filter matches FDA's own wording and names the wordings FDA uses for that gene.
- `get gene TTF1` and `get gene MST1`: when the typed symbol is also another gene's HGNC alias or previous symbol, the reply stays `complete` on the symbol's gene and carries a notice naming the other gene and the call that opens it (factual HGNC data; no clinical choice).
- `search trial --condition "Crohn's disease"` and other free-text conditions: a notice that the registry's text search varies with wording and that `--condition-id` is stable.
- `search trial --country USA`, `US`, `UK`: accepted as aliases of the listed country values (command line and MCP), or the refusal names the exact value; never a bare refusal for a common form.

## Why

1417's developer left these open (S5 items and the 1417 country aliases). Ian, 2026-12-08: BioMCP proxies; fix wrong proxying, no clinical review.

## Proof

- Proof: a saved-reply case per bullet failing on main; sweep groups for PD-L1/PDL1/CD274, TTF1, and USA/United States; `make landing-gate`.

## Starts from

- Starts from: finding S5; `crates/biomcp-query/src/gene/name_rule.rs`; the diagnostic and trial filters.
