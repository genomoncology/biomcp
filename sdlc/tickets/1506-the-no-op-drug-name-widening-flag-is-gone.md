# 1506 — The no-op drug-name widening flag is gone

Status: COMPLETE.
Landed: 4d4a21c5a04da064f423c4912e69751a5f119596

## Outcome

The no-op `--expand-drug-names` flag is gone from the drug and adverse-event query types, the CLI, the MCP schema, tests and `release/notes.md`. A caller who passes it gets the normal unknown-option error.

## Why

The 1.0 adversarial review (2026-12-12, finding N5, blocking): the 2026-11-01 no-backwards-compatibility decision rules out "aliases or no-op flags". This flag is "Accepted for one release" (`crates/biomcp-types/src/drug/search.rs:75-77`), was never a 0.9.3 name, and sits in the schemas the 1.0 baseline cut (1495) freezes.

## Starts from

`crates/biomcp-types/src/drug/search.rs:75-77` and its validation at `:549-556`; every reply or query schema and case that names it; `release/notes.md:77`.

## Keeps

Name widening where it is automatic today; every other option.

## Proof

A case: the flag is refused as unknown. Schemas regenerated, `make schema-release-check`, the drug and adverse-event cases, the docs check, the fast check.
