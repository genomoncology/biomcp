# 1527 — Pin renamed BioData commit 266f36b1 and update workspace references

Status: COMPLETE.
Landed: 1b90a82a643df5134b6c2324ca311fba6b0539c4

## Outcome

BioMCP pins BioData commit `266f36b100fe518b0b73fc44cf51e1150cc269c1` across `Cargo.toml`, `Cargo.lock`, and `deny.toml`, updates all workspace Rust references for the four pre-1.0 BioData renames (`FrameworkCode`, `SourceIdentifier`, `SourceIdentifierNamespace`, `SourceConcept`, `RefusalCode`, `InputRefusalCode`), refreshes checked-in schemas and site reference pages, and re-cuts the 1.0.0 schema baseline cleanly so `make schema-release-exact`, `make docs-check`, and `make handoff-check` pass.

## Why

BioData renamed four generic top-level types (`Coding` -> `FrameworkCode`, `Identifier`/`IdentifierNamespace` -> `SourceIdentifier`/`SourceIdentifierNamespace`, `Concept` -> `SourceConcept`, `Code`/`InputCode` -> `RefusalCode`/`InputRefusalCode`) at `266f36b100fe518b0b73fc44cf51e1150cc269c1` without changing any serialized JSON field names or wire payloads. BioMCP must re-pin to this commit before cutting the final 1.0 release candidate.

## Decisions

- Ian (2026-12-14): Keep BioData hidden/unpublicized behind an exact pinned commit (`266f36b100fe518b0b73fc44cf51e1150cc269c1`, version `=1.0.0-dev.1`), with no public BioData 1.0 tag.
- PM decision (2026-12-14): Update `Cargo.toml`, `Cargo.lock`, and `deny.toml` to pin exact commit `266f36b100fe518b0b73fc44cf51e1150cc269c1` (all three must match per `sdlc/relay.json` preflight).
- PM decision (2026-12-14): Update all workspace Rust imports and references across `crates/` (including `biomcp-adapters`, `biomcp-query`, `biomcp-types`, `biomcp`, `biodata-convert-example`, and tests) for:
  - `Coding` -> `FrameworkCode`
  - `Identifier` -> `SourceIdentifier` and `IdentifierNamespace` -> `SourceIdentifierNamespace`
  - `Concept` -> `SourceConcept`
  - `Code` -> `RefusalCode` and `InputCode` -> `InputRefusalCode`
- PM decision (2026-12-14): Regenerate checked-in schemas (`make schema-generate`), update any generated site reference pages (`site/scripts/gen-reference.mjs` / `site/scripts/gen-answers.mjs` if changed by `$defs` type names), verify `release/notes.md`, `CHANGELOG.md`, and `CITATION.cff` are consistent and free of user-facing BioData promotion, and re-cut the 1.0.0 schema baseline (`make schema-baseline-recut`).
- PM decision (2026-12-14): Do not bump any `biomcp.*` schema major version if only `$defs` type names changed and wire shapes remain identical; if BioMCP's schema comparison flags `$defs` renames across `#/$defs/...` references, verify whether `crates/biomcp-types/tests/schemas/` needs the same local `#/$defs/` wire-shape resolution without weakening structural checks. Keep all serialized reply JSON payloads byte-identical.

## Starts from

- `Cargo.toml`, `Cargo.lock`, `deny.toml`
- `crates/biomcp-adapters/src/` (`assertion.rs`, `chembl/cell.rs`, `civic/claim_content.rs`, `civic/claim_vocab.rs`, `civic/variant_claims.rs`, `civic/variant_subject.rs`, `faers/detail_map.rs`, `jats/mod.rs`, `mapped.rs`, `oncokb/variant_labels.rs`, `oncokb/variant_map_support.rs`, `reactome/relations.rs`, and any other callers)
- `crates/biomcp-query/src/` (`pathway/membership.rs`, `trial/get/page/eligibility.rs`, and any other callers)
- `crates/biomcp-types/` and `crates/biodata-convert-example/`
- `release/schema-baseline.json` and `release/schema-baseline.tar.gz`
- `site/` generated reference pages

## Keeps

All CLI and MCP commands, reply JSON payloads and field names, `biomcp.*` schema IDs, offline build behavior, public-text cleanliness (`scripts/check_docs.py` `internal_names`), and zero user-facing BioData prose in `release/notes.md`, `ROADMAP.md`, and `site/`.

## Proof

1. `Cargo.toml`, `Cargo.lock`, and `deny.toml` all pin `266f36b100fe518b0b73fc44cf51e1150cc269c1`.
2. `make schema-release-exact` (or `make schema-release-check` after `make schema-baseline-recut`) passes with all 327 schemas matching byte for byte.
3. `make docs-check` and `site/` build pass cleanly, and `scripts/check_docs.py` `internal_names` passes.
4. `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

Final `make schema-baseline-cut` on landed main (if needed for clean release-candidate ancestry), full qualification suite (`make full-suite`, live check, stress, mutation, 5-platform packaging), six Terra persona runs, and final adversarial review follow once this ticket lands.
