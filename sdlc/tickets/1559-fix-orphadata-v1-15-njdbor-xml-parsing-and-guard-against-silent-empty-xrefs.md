# 1559 — Fix Orphadata v1.15 NJDBOR XML parsing and guard against silent empty xrefs

Status: COMPLETE.
Landed: f1f377f5ca8863bda05eadd0bd3815e3c57734f8

## Problem

Live Orphadata XML releases (`v1.15`, released 2026-12-14) migrated `en_product1.xml` from `<JDBOR>` to `<NJDBOR>`, renaming `<ExternalReferenceList>` / `<ExternalReference>` / `<Source>` / `<DisorderMappingRelation>` to `<DisorderExternalReferenceSourceAssociationList>` / `<DisorderExternalReferenceSourceAssociation>` / `<ExternalReferenceSource><Source>` / `<DisorderMappingProximityRelationship>`.

Because `ExternalReferenceList` is `Option` in `crates/biomcp-adapters/src/orphadata/product1.rs`, `biomcp sync orphadata --xrefs` downloads the 74.3 MB file (`11,692` disorders) and succeeds silently with **0 of 11,692 rows having any OMIM mappings (`"omim":[]`)**. As a result, `get disease ORPHA:... xrefs --source orphadata` returns `status: absent` for 100% of ORPHA IDs on live data.

## Goal

1. Audit **every** Orphadata product XML that BioMCP fetches (`product1`, `product4`, `product6`, `product9`, etc.) against the live `v1.15` `<NJDBOR>` schema so no sibling product XML fails or silently drops records.
2. Update `crates/biomcp-adapters/src/orphadata/` (`product1.rs` and any other affected parsers) to parse **both** the new `<NJDBOR>` (`v1.15+`) structure and the legacy `<JDBOR>` structure cleanly without losing OMIM mappings, relations, or metadata.
3. Add a fail-loudly sanity guard during `sync orphadata` / bundle parsing so a schema rename can never silently write an all-empty mapping index (e.g., fail with a clear error when thousands of disorders parse with zero OMIM/HPO/gene associations instead of silently committing an empty index).
4. Add outside-in tests covering both `<NJDBOR>` (`v1.15`) and legacy `<JDBOR>` fixtures (including the non-zero mapping guard) and verify `get disease ORPHA:... xrefs --source orphadata` returns OMIM mappings cleanly.
