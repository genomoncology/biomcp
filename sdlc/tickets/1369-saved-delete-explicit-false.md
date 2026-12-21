# 1369 — saved-delete-explicit-false

Status: COMPLETE.
Landed: 8c7c389edbeecdaaf7e9596c63b68db3f201e39d

Milestone: 10

## Outcome

`biomcp saved delete` deletes every saved record only when the caller asks for it with a true value:

- `biomcp saved delete --all=false` with no name deletes nothing, exits non-zero and says it needs a name or `--all`.
- `biomcp saved delete` with neither a name nor `--all` deletes nothing and gives the same refusal.
- `biomcp saved delete --all` and `--all=true` still delete every saved search, list and note.
- The parsed value is checked before the store is opened for deletion.

## Why

The 1.0 adversarial review's only critical finding: `biomcp saved delete --all=false` deleted a disposable list and returned success (job j52801, rechecked by the PM). The parser counts an explicit false as a supplied flag, which waives the name, and the store reads an absent name as every record, so notes, searches, their snapshots and lists go. It blocks the core release. Finding 1 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md).

## Proof

- Proof: regression witness on 56f25ca7e: a private store with one list, then `biomcp saved delete --all=false` exits 0 and a later read returns zero lists (j52801). The fixed build keeps the list.
- Proof: outside-in CLI cases on a disposable store with one note, one search and one list: `--all=false` preserves all three; no target preserves all three; `--all` deletes all three. The typed MCP delete keeps its own target and confirmation, and its existing cases still pass.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp/src/grammar/process_arguments.rs:6–11`, `crates/biomcp/src/grammar.rs:116–129`, `crates/biomcp/src/saved_note.rs:57–80`, `crates/biomcp/src/saved.rs:380–385` and `crates/biomcp-query/src/store/saved/store.rs:365–381`, at 56f25ca7e.

## Keeps

- Keeps: explicit Boolean values on other flags; the typed MCP delete path; an intentional all-record deletion.

## Defers

- Defers: nothing.

## Changes

- Changes: the saved delete argument check in `crates/biomcp/src/saved.rs` or its grammar, and the saved-work cases.
