# 1437 — guard-against-content-types-in-core

Status: COMPLETE.
Landed: a5067a99c1f4065df60d8fe80aaec9e9a4182d02

## Outcome

`make ratchets` fails when a struct or enum is added to `crates/biomcp-types`, or a `pub` one to `crates/biomcp-adapters`, that is on neither the wrapper list nor a family's pending list, and when a listed wrapper holds a plain content field. The pending lists hold today's 237 content types, one file per family, and can only shrink.

## Why

The [2026-12-09 audit](../records/2026-12-09-architecture-and-biodata-audit.md) found most content types still declared in core and nothing that stops more being added. This guard is step one of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)); every family ticket after it deletes its lines.

## Starts from

- Starts from: section 2 of `sdlc/planning/biodata-move.md` (the design: where it lives, what it scans, its five rules, how the lists shrink) and `sdlc/planning/biodata-move-classification.json` (the seed: every type marked content or wrapper, with family and reason). In code: `crates/biomcp/tests/ratchets.rs`, `ratchets/module_shape.rs` for the only-falls ceiling, `ratchets/source.rs` for the `tokens` helper.

## Keeps

- Keeps: no product code changes and no reply changes. The classification is checked against current main, not trusted: a type the seed misses or misplaces is fixed in the lists, and the handoff names each correction.

PM decision, 2026-12-09: if the field rule (rule 4) needs more than about 150 `Type.field` exceptions at seeding, record them as starting exceptions in the wrapper list with the reason "seeded" and let each family ticket remove its own; do not judge each one here.

## Proof

- Proof: `cargo test --locked -p biomcp --test ratchets content_types`, including the two synthetic-tree tests (a new struct holding `classification: Text` fails; one holding only BioData items and a total passes); the landing gate.