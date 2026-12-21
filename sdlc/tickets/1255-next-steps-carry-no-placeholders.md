# 1255 — next-steps-carry-no-placeholders

Status: COMPLETE.
Landed: 210a54144c8fb9e31e58d131c5819a1b3673333a

Milestone: 10

## Outcome

No next step or error suggestion anywhere in BioMCP carries a literal placeholder value that a model would copy, such as an example ID or the number 1. Each carries the real value from the request or reply, or is a step that needs no placeholder. A test fails on any next step that carries one.

## Why

Found in a run of all 100 items of the public CIViC MCP benchmark (Schimmelpfennig et al., Bioinformatics Advances 2026, vbag209) through BioMCP MCP tools only, GPT 6 Luna, 2026-11-28: 88 of 126 positive labels right. A reading of the 31 missed items found BioMCP usability faults behind 27 of them; reach is complete. The CIViC `civic_profile: 1` next step (ticket 1251) shows the failure mode: models copy suggested calls exactly. Any other next step with an example value has the same risk.

## Proof

- Proof: an audit listing every next step and error suggestion that carried a placeholder, each fixed; a test over the recorded cases and generated suggestions that fails when a next step carries a value that came from neither the request nor the reply.

## Starts from

- Starts from: the next-step builders in `crates/biomcp-query/src/` and the error suggestions in `crates/biomcp/src/grammar/`.

## Keeps

- Keeps: help examples, which are documentation and may use example values.

## Audit

Each next step and error suggestion found carrying a value from neither the call nor the reply, and its fix:

- Corrections filled a missing integer option with its schema minimum (`grammar/recovery.rs` `candidates`): `--civic-profile 1` (fixed by name in 1251) and `--drug-index 0` for a FAERS identifier section, the one other field reachable. The minimum is no longer offered for any field; help stays.
- `search drug --source fda-withdrawn-approvals` with no query offered three calls with example words (`2026`, `tazemetostat`, `epithelioid sarcoma`) (`grammar/conflicts.rs`). It now offers help, and its message gives the form with `<TEXT>`.
- Refusal text that told the caller to add an example value now gives a placeholder: `--drug-id RxNorm:32968` (PGx phenotype filter), `--received-from 2021 --received-to 2025` (adverse-event received counts), `HP:0001263,HP:0001250` (phenotype set options), `--gene BRAF --protein V600E` and `--gene PTEN --coding c.333G>T` (get variant identifier).

Kept: labelled examples in refusal text that name what they are (`C3224 (melanoma)`, `RxNorm:32968 for clopidogrel`, per 1007); the unsent `LabelSectionMissing` text; the article outline's `--find <text>` fill-in, which is a bracketed placeholder; limits, offsets, pages and cursors, which size or place a read rather than choose its record.

Proof: `crates/biomcp/tests/runner/next_values.rs` checks every step of every recorded case and every generated correction in `argument_recovery.json`.
