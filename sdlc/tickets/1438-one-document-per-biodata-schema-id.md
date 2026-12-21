# 1438 — one-document-per-biodata-schema-id

Status: COMPLETE.
Landed: 82bd4dc0fecdc45e0cadc32f43b2a8dd18bbf959

## Outcome

`biomcp schema biodata.NAME/N` prints BioData's published document byte for byte, for every `biodata.*` ID core serves, and a test fails if any served `biodata.*` document differs from the pinned BioData crate's.

## Why

Core generates and ships its own copy of 83 `biodata.*` schemas; 40 differ in text from the file BioData publishes under the same ID ([audit](../records/2026-12-09-architecture-and-biodata-audit.md), finding 3). The docs site's BioData reference is generated from BioData's copy, so the same ID names two documents.

PM decision, 2026-12-09: core stops generating its own copies of `biodata.*` documents and serves BioData's. The reply-flavoured definitions (open enums, `Reply_*` names, no `additionalProperties`) live only inside `biomcp.*` reply documents.

## Starts from

- Starts from: `crates/biomcp-types/tests/schemas/registry.rs` (`common_registry`), `tests/schemas/generation.rs`, `crates/biomcp/build.rs`, the files under `crates/biomcp-types/schemas/` whose `$id` starts `biodata.`, and `biodata::schema::published()` from biodata-public 0032. Section 3, ticket 0-3, of `sdlc/planning/biodata-move.md`.

## Keeps

- Keeps: every `biomcp.*` document unchanged; every schema ID; the case runner still validates each reply against the schema its `schema` field names.

## Proof

- Proof: the new comparison test; `make schema-release-check`; `cargo test --locked -p biomcp --test cases schema/`; the landing gate. While developing, the branch pins BioData at the 0032 branch commit in `Cargo.toml`, `Cargo.lock` and `deny.toml`; the lander re-pins to BioData main once 0032 lands.

Depends on: 1437