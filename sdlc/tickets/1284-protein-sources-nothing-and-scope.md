# 1284 — protein-sources-nothing-and-scope

Status: COMPLETE.
Landed: 6308dd91409f1bbfd3fbb482ed92f92a7f877e23

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: UniProt, InterPro, STRING, Complex Portal.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

## Evidence

- UniProt: `protein features P02340`, `protein structures`, `protein isoforms` are `failed`, exit 4, source `ok` for a mouse protein; ticket 1228 fixed `get protein` only.
- InterPro: `protein domains P02340` is `failed` `bad-reply` (mouse protein); `protein domains A0A0A0MS99` returns rows for an unreviewed entry that `get protein A0A0A0MS99` refuses: the two routes must agree on scope.
- STRING: `get protein Q05BU3 --section interactions` is `partial`, `failed not-found`, a `--fresh` step; STRING answered HTTP 404 "not found".
- Complex Portal: `protein complex-members P00533 --complex CPX-1056` is `failed` `bad-reply` (a mouse complex). Help omits Complex Portal's human-only scope and STRING's score cutoff: state both.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.

## Starts from

- Starts from: the protein routes in `crates/biomcp-query/src/protein/` and their adapters.

## Keeps

- Keeps: Real outages still read `failed` with their reason.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{uniprot,interpro,string,complex_portal}/`, `crates/biomcp-query/src/protein/`, protein cases.
