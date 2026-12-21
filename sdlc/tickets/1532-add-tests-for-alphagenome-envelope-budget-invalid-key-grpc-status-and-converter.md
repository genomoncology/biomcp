# 1532 — Add tests for AlphaGenome envelope budget, invalid-key gRPC status, and converter CLI

Status: COMPLETE.
Landed: 26f80973e1bfd204ae20c9cf495db38d11ebdf4e

## Outcome

Tests in `biomcp-adapters` and `biodata-convert-example` directly exercise `EnvelopeBudget::message`, `alphagenome::key_check`'s `invalid_key_message` predicate on gRPC `INVALID_ARGUMENT` responses, and the `biodata-convert-example` CLI binary's JSON output path, closing the three test gaps surfaced by 1.0 mutation calibration without changing any shipped product behavior.

## Why

Mutation calibration and targeted `cargo-mutants` proofs identified three genuine test gaps:
1. `crates/biomcp-adapters/src/alphagenome/envelope_budget.rs` (`EnvelopeBudget::message`): existing limit tests use limits so small that `TensorStream::account` already rejects the message downstream, leaving outer-envelope-only budget enforcement unexercised.
2. `crates/biomcp-adapters/src/alphagenome/key_check.rs` (`invalid_key_message`): existing rejected-key tests use gRPC status `UNAUTHENTICATED` (16), never `INVALID_ARGUMENT` (3) with a `grpc-message` header, leaving both `true` and `false` branches of `invalid_key_message` unexercised.
3. `crates/biodata-convert-example/src/main.rs` (`fn json`): existing tests call library converters directly and never execute the `biodata-convert-example` binary on a saved reply fixture.

## Decisions

- PM decision (2026-12-15): Test-only ticket — touch ONLY test files under `crates/biomcp-adapters/tests/` and `crates/biodata-convert-example/tests/` (zero changes under `crates/*/src/`, zero changes to `release/mutations.py`, so this ticket batch-lands cleanly alongside `1531` and keeps all `aa3b57a7` product artifacts valid).
- PM decision (2026-12-15):
  1. In `crates/biomcp-adapters/tests/score_variant.rs`, add a test where an outer scoring reply message (metadata + valid tensor) exceeds `message_bytes` or `wire_bytes` while its inner tensor stays within tensor limits, proving `EnvelopeBudget::message` alone rejects it.
  2. In `crates/biomcp-adapters/tests/` (e.g. `alphagenome_registration.rs` or `score_variant.rs`, using the existing local TLS/gRPC test harness), test `alphagenome::key_check` against gRPC `INVALID_ARGUMENT` (status 3) with both an API-key-not-valid `grpc-message` (must be classified as invalid/rejected key) and an unrelated `INVALID_ARGUMENT` `grpc-message` (must NOT be classified as invalid key), catching both `true` and `false` mutants of `invalid_key_message`.
  3. In `crates/biodata-convert-example/tests/convert_example.rs` (or a module mounted by it), add a test executing `env!("CARGO_BIN_EXE_biodata-convert-example")` on one existing saved reply fixture and asserting the stdout JSON contains the real converted record (not `null` / empty object), catching `replace json -> Ok(Default::default())`.
- PM decision (2026-12-15): Keep every modified test file within the 600-line structural file ratchet (`repository_obeys_structural_contract`).

## Starts from

- `crates/biomcp-adapters/src/alphagenome/envelope_budget.rs`, `crates/biomcp-adapters/src/alphagenome/key_check.rs`, `crates/biomcp-adapters/tests/score_variant.rs`, `crates/biomcp-adapters/tests/alphagenome_registration.rs`
- `crates/biodata-convert-example/src/main.rs`, `crates/biodata-convert-example/tests/convert_example.rs`

## Keeps

All shipped product code (`crates/*/src/`), schemas, release metadata, and public-text hygiene (`scripts/check_docs.py` `internal_names`) unchanged.

## Proof

1. Targeted remote job confirms `cargo test --locked -p biomcp-adapters --test adapters -p biodata-convert-example --test convert_example` passes AND targeted `cargo mutants` against `envelope_budget.rs:19`, `key_check.rs:14`, and `biodata-convert-example/src/main.rs:46` catches all three (`CaughtMutant`, 0 `MissedMutant`).
2. `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

Running multi-shard 1.0 mutation calibration (`--measure --shards 4`) and the planned 1.0 mutation pass runs immediately after `1531` and `1532` batch-land.
