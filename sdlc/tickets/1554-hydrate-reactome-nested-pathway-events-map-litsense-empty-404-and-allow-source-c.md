# 1554 — Hydrate Reactome nested pathway events, map LitSense empty 404, and allow --source clinvar with --coding

Status: COMPLETE.
Landed: efe8b2a4dc68c900292cc925baaaf277065154e3

# Hydrate Reactome nested pathway events, map LitSense empty 404, and allow --source clinvar with --coding

## Problem

Live multi-case agent evaluations exposed three high-impact adapter/query bugs:

1. **Reactome `pathway events` drops nested `@JsonIdentityInfo` reaction IDs and names (`crates/biomcp-adapters/src/reactome/relations.rs:144-214`):** When Reactome returns bare integer `dbId` references (`raw::Event::Database(db_id)`) in `containedEvents`, the full reaction objects (`stId`, `displayName`, `schemaClass`, etc.) are already nested inside the exact same JSON response. Dropping them strips reaction IDs and names from `get pathway ID events` (e.g. `R-HSA-70221`, `R-HSA-70171`).
2. **LitSense 0-hit HTTP 404 surfaces as a hard failure (`crates/biomcp-adapters/src/litsense/mod.rs:49-57`):** LitSense2 returns HTTP 404 with `"No sentences share at least 30% of words..."` when a search matches no sentences. Returning `status: "failed"` (`isErr: true`) tricks agents into retrying or thinking the service is down.
3. **`search variant --gene ... --coding ... --source clinvar` is rejected (`crates/biomcp-types/src/query/variant_search.rs:255`):** Validation requires `f.source.is_none()` even though `--coding` documentation explicitly states it searches literally in ClinVar with `--gene`. Also `ArgumentCombination` errors (`messages.rs:53`) dump a long flag list instead of naming the conflicting flags cleanly.

## Goal

1. Index nested `dbId` objects from the raw Reactome `containedEvents` JSON response and hydrate `raw::Event::Database(db_id)` entries with zero extra HTTP calls; add an outside-in test using a nested `@JsonIdentityInfo` fixture.
2. Map LitSense2's HTTP 404 empty-match response to a clean 0-hit result (`items: []`, source `state: "ok"`) with a concise request-guidance notice explaining LitSense's 30%-word-overlap matching rule (while keeping genuine transport/unexpected 404 errors as failures); add an outside-in test.
3. Allow `matches!(f.source, None | Some(VariantSource::Clinvar))` when `--coding` is supplied in `search variant`, clarify `help search variant` for `--coding` + `--source`, and make `ArgumentCombination` error text concise and clear; add an outside-in test for CLI and MCP.
4. Keep existing 1.0 schemas unchanged (zero breaking schema changes).
