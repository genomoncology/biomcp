# 1378 — changed-proof-selector-build-dir

Status: COMPLETE.
Landed: 4f3840c931f18d9e157279df9f0ef55519544153

Milestone: 10

## Outcome

The changed-tool-proofs stage selects the affected proof for every path it depends on. A change confined to a module under `crates/biomcp/build/` selects the schema proof that checks its generated descriptions, and a change to the gene recording directory selects the proof that reads it. No changed path that a proof reads selects zero proofs and returns success.

## Why

Finding 15 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md), medium and nonblocking for the binary, accepted before the next selection change. The full suite still runs these proofs, but the focused stage can pass a change it never tested, which is the gap the plan's root cause analysis is about.

## Proof

- Proof: regression witness on 56f25ca7e: `scripts/changed_tool_proofs.py` given a single changed module under `crates/biomcp/build/` selects zero proofs; given a changed file in the gene recording directory, it misses the proof that reads it.
- Proof: a script test that feeds each mapped path to the selector and asserts it selects its affected proof, including the build module and the gene recordings.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `scripts/changed_tool_proofs.py:30–55,80–88`, `crates/biomcp/build.rs:8–15,39`, `crates/biomcp/tests/runner/schema_proof.rs:267–288` and `crates/biomcp/tests/runner/schema_evolution.rs:5–13`.

## Keeps

- Keeps: the full suite's proofs; the selector's existing mappings.

## Defers

- Defers: nothing.

## Changes

- Changes: `scripts/changed_tool_proofs.py` and its script test.
