# 1510 — Core pins BioData 1.1.1 and serves no unreached definition

Status: OPEN.

## Outcome

Core pins BioData v1.1.1 (3f40f24) in `Cargo.toml`, `Cargo.lock` and `deny.toml`. The regenerated `statement.json` loses only the definitions nothing reached, and the `BIODATA_UNREACHED` exception in the schema reach test is deleted. No other change.

## Why

BioMCP's 1.0 adversarial review (2026-12-12, finding R3 (a)) asked for no named exception at release, and BioData 0057 pruned the leftovers. This lands before 1495, so that 1495's baseline cut can name a main commit that already holds these schemas.

## Proof

Schema generation with no drift, the schema release check against main's current baseline, the schema tests, then the landing gate.
