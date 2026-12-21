# 1427 — gene-rule-remaining-commands

Status: COMPLETE.
Landed: 29823d1f4cf50da1e9c8930f630c5887ffea3919
Opened as: 2026-12-09. Release-blocking.

Milestone: 10

## Outcome

The 1421 gene name rule (HGNC symbol, alias, previous symbol; one normalised spelling; UniProt synonyms; several genes give `partial` with candidates; a failed lookup gives `partial`) is used by the remaining commands that take a gene: `get study --gene`, `search pgx`, `get pgx` and pgx annotations, `search protein --gene`, `search pathway --gene`, `search diagnostic --gene` (keeping its FDA spelling offers), and `search cell-line --gene`. No command answers a several-gene alias silently as typed, and none checks HGNC only after a zero result.

## Why

The 1421 review found these six still resolve genes their own way (`sdlc/records/2026-12-08-rca-name-resolution.md`). Split from 1421 so the rule lands for the commands it already covers.

## Proof

- Proof: a saved-reply case per command for an alias (HER2) and a several-gene alias (MLL2), failing on main; the live sweep gains a group per command; `make landing-gate`.

## Starts from

- Starts from: `crates/biomcp-query/src/gene/name_rule.rs` and each command's search.
