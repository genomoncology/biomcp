# 1291 — clinpgx-gene-through-hgnc

Status: COMPLETE.
Landed: c03ed627260779b4238fc3be479d33ac30d3b3bd

Milestone: 10

## Outcome

ClinPGx gene inputs resolve through HGNC before asking, so letter case does not change the answer, and no match reads `absent` with no `--fresh` step; drug inputs behave the same way across `search pgx` and `get pgx annotations`.

## Why

Finding F15 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `search pgx --drug Warfarin --source clinpgx` is `failed` `not-found`, exit 4, with a `--fresh` step; `warfarin` returns 90 rows (j50375). `get pgx annotations --gene nudt15` is `absent`. CPIC accepts either case. `get pgx annotations --gene CYP2C9 --source clinpgx --drug Warfarin` works where the search fails.
- Weigher: resolve the gene through HGNC (no text heuristic); `absent` for no match.

## Proof

- Proof: Outside-in cases on recorded replies: `nudt15` and `NUDT15` give the same rows; `Warfarin` and `warfarin` give the same rows; an unknown gene is `absent`, exit 1, no `--fresh` step.

## Starts from

- Starts from: the ClinPGx adapter and the pgx routes in `crates/biomcp-query/src/pgx/`.

## Keeps

- Keeps: CPIC behaviour.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/clinpgx/`, `crates/biomcp-query/src/pgx/`, pgx cases.
