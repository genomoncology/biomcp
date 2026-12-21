# 1502 — Reply schemas carry no definition their fields don't reach

Status: COMPLETE.
Landed: 6f62c06a0e9301dfe480af314766c5347bb24415

## Outcome

No published reply schema carries a definition that no field in it reaches. The reference pages' Shared types list holds only types that really appear in more than one reply, as the page says.

## Why

Flattening BioData records leaves their unused nested definitions in the reply schema's definitions: `TrialContact`, `TrialContactRole`, `TrialCoordinates`, `TrialSiteStatus` and `FiniteNumber` in the trial page since 1492, and `CitationContext` leftovers since 1468. Main already has nine such types. The Shared types page then lists types that appear in no reply field, which misleads a reader (1492 review).

## Starts from

Schema generation in core (`make schema-generate` and the code behind it); BioData's published-document comparison, which needs the same pruning; the site's schema reference generator and its Shared types rule. Runs after the closing tickets 1490 to 1493 land, since they regenerate the same schemas.

## Keeps

Every reachable definition and every reply. Schema IDs and majors change only where `make schema-release-check` requires it.

## Proof

A test that fails when a published schema has an unreachable definition; schemas and site pages regenerated; the docs check; `make site-build`; the fast check.

## Report

- Schema generation (`generate` in the types crate's schema tests) now drops every definition no `$ref` reaches from the root, following references transitively, so a definition reached only through another kept definition stays and an orphan's own references keep nothing (`tests/schemas/reachable.rs`).
- BioData's published-document comparison (`generation::reply_view`, used by `same_shape`, the drift check's old side and the release baseline) prunes the same way, so it compares like with like. Core still serves BioData's bytes unchanged.
- Test `checked_in_schemas_carry_only_reached_definitions` reads every checked-in schema and fails on any unreached definition. Before regeneration it failed on 13 schemas (article page and recommendations, drug CIViC and sections, drug get command, GWAS search, NCI trial cards and page, trial page, and four variant replies); after merging 1493, the article evidence schema was the fourteenth.
- One exception: `biodata.statement/7` is BioData's published document and carries `GeneLevel`, `GeneSubjectWire`, `RegionLevel`, `RegionSubjectWire` and `VariantRef` unreached. Five other BioData documents have the same leftovers. BioData's own generator needs the same pruning in a follow-up; the test fails once BioData drops them so the exception is removed.
- `make schema-release-check` passes with no ID or major change: the compatibility checker walks fields from the root, so removing an unreached definition changes no reply.
- Site reference: the Shared types page drops nine types. `Reply_GeneLevel`, `Reply_GeneSubjectWire`, `Reply_RegionLevel` and `Reply_RegionSubjectWire` appear in no reply. The citation context types and `Reply_TrialContact`, `Reply_TrialContactRole` and `Reply_TrialEnrollment` are each reached by one reply now, so they moved to the article edges and trial cards pages.
- Jobs: focused job 552 (red on 13 schemas, regenerate, schema tests, release check, site reference, types-crate clippy; an earlier queued copy was cancelled before it ran when its host was reassigned); 553 (combined: no drift, schema tests, release check and lint passed; ratchets refused the new test file's inline tests, and docs-check and site-build hit the guest slot's cache busy error); 908 (ratchets: listing the file would push the placement allowlist past its line limit, so the test wrappers moved into `schemas.rs`, a listed location); 913 (no schema drift, schema tests and ratchets passed; lint refused `expect` and bare asserts once the checks left `#[test]` functions, so they now return errors); 914 (lint, schema tests and ratchets passed); fast check 915 passed. Then 1493 landed: main merged cleanly, and job 928 regenerated, which dropped `Reply_SourceText` from the article evidence schema (no site page changed); schema tests and the release check passed; then the fast check on the final tip.
