# 1294 — myvariant-assembly-get-and-search

Status: COMPLETE.
Landed: 55ec72f141bfa9c981633b5202c7b5e1b355bb84

Milestone: 10

Depends on: 1274

## Outcome

`get variant` and `search variant` on MyVariant.info use the same default assembly, or each reply states the assembly it used in its `query`; a search with no `--build` never silently reads a different index from the get that offered it.

## Why

Finding F21 (MyVariant.info) and the step 2, 5 and 6 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `get variant` defaults to GRCh38 and `search variant` to the source's hg19 index, stated nowhere. `search variant --source myvariant --query '_exists_:snpedia'` returns hg19 rows with no build in `query`.
- Ticket 1274 makes next steps carry the build; this ticket settles the default and states it.

## Proof

- The [raw search replay](../../tests/cases/variant/candidate-search-build.yaml) checks the default lookup and search against the same GRCh38 record. The [protein search replay](../../tests/cases/variant/search-shorthand.yaml) checks GRCh38 protein selectors on the CLI and MCP.
- The [GRCh37 protein replay](../../tests/cases/variant/search-protein-selector.yaml) preserves explicit requests against the older index.

## Starts from

- Starts from: `crates/biomcp-types/src/query/variant_search.rs` and the MyVariant adapter.

## Keeps

- Keeps: explicit `--build` calls, the requirement for a build on region searches, and the assembly the source states for each returned coordinate.
- PM decision (2026-12-01): default unqualified MyVariant get and search to the GRCh38 index and echo the effective assembly. This changes the default search index from ticket 0107. Continue to distinguish the index queried from the assembly of a returned coordinate.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-types/src/query/variant_search.rs`, `crates/biomcp-adapters/src/myvariant/`, variant cases.
