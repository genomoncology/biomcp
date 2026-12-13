# 1510 — Core pins BioData 1.1.1 and serves no unreached definition

Status: COMPLETE.
Landed: c9d20b2e70ec1f9cd9be162b68d66b68331307d9

## Outcome

Core pins BioData v1.1.1 (3f40f24) in `Cargo.toml`, `Cargo.lock` and `deny.toml`. The regenerated `statement.json` loses only the definitions nothing reached, and the `BIODATA_UNREACHED` exception in the schema reach test is deleted. No other change.

## Why

BioMCP's 1.0 adversarial review (2026-12-12, finding R3 (a)) asked for no named exception at release, and BioData 0057 pruned the leftovers. This lands before 1495, so that 1495's baseline cut can name a main commit that already holds these schemas.

## Proof

Schema generation with no drift, the schema release check against main's current baseline, the schema tests, then the landing gate.

## Report

- `Cargo.toml`, `Cargo.lock` and `deny.toml` pin BioData v1.1.1, 3f40f24fd8f07ffcd5eae7854acd6b7578dee3a5, in place of bfb4c3f. Between them BioData moved its version and docs (v1.1.0) and, in 0057, dropped definitions no field reaches.
- Of the 85 `biodata.*` documents core serves, only `statement.json` (`biodata.statement/7`) changes: its unreached definitions are gone, byte for byte as BioData publishes it.
- `BIODATA_UNREACHED` and its stale and fixed checks are deleted from `crates/biomcp-types/tests/schemas/reachable.rs`; every served schema now carries only reached definitions.
