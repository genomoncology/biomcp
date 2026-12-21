# 1421 — one-gene-name-rule

Status: COMPLETE.
Landed: ceaf66a84b9bf6c5dd389843a3737ca3d51263d6

Milestone: 10

## Outcome

Every command that takes a gene looks it up through HGNC before searching, with one rule for aliases (HER2 to ERBB2), ambiguous aliases (several genes: `partial` with the candidates) and lookup failure (`partial` with the reason). Variant search uses it on every search, not only after a zero result with `--protein`; recurrence accepts aliases; `get protein` gives a gene symbol the same answer as its accession.

## Why

`sdlc/records/2026-12-08-rca-name-resolution.md`: trial and article search resolve genes first, variant search only after zero results, and recurrence only on the exact symbol, so ClinVar returns 0 for HER2 and 850 for ERBB2, both `complete`.

## Proof

- Proof: same-question cases from saved replies for HER2/ERBB2 in variant search and recurrence, an ambiguous alias, and a protein symbol against its accession, each failing on main; the live sweep's gene groups agree; `make landing-gate` passes.

## Starts from

- Starts from: the RCA evidence; `crates/biomcp-query/src/variant/search.rs:30-48` and the shared HGNC lookup the trial and article searches use.

## Absorbs

- Absorbs: 1413 (variant search resolves gene aliases) and the protein accession case of 1417.

## Defers

- Defers: `get study --gene`, pgx, `search protein --gene`, `search pathway --gene`, `search diagnostic --gene` and `search cell-line --gene` to 1427 (release-blocking), split after the 1421 review so the rule lands for variant search, recurrence, GWAS, `get gene` and `get protein` now.
