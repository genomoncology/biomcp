# 1370 — saved-export-one-state

Status: COMPLETE.
Landed: 67ee6bcccb822b701331a86a23705871bedc8348

Milestone: 10

## Outcome

A successful `biomcp saved export` describes one committed state, and never mistakes an unreadable data folder for an empty account:

- Export reads searches, lists, notes and snapshots inside one SQLite read transaction. When a saved-search check commits during an export, the export holds either the whole state before that commit or the whole state after it, never an unchecked search beside its first snapshot.
- The saved database path is checked with `try_exists()`. A database that is truly absent still exports as empty with success. A path that can't be inspected, for example after a directory permission change, fails with the existing storage error and a non-zero exit.

## Why

Findings 2 and 3 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md), both high and both blocking the core release. Export reads each table in its own query, so its JSON can describe a state that never existed. And `Path::exists()` returns false when the path can't be inspected, so a backup taken after a permission change looked like an empty account: job j52798 returned success with one, zero, then one list as access was present, denied, then restored. A successful saved-work operation should describe one committed state.

## Proof

- Proof: regression witnesses on 56f25ca7e: job j52798's readable, inaccessible and restored folder sequence returns a complete export each time (1, 0, 1 lists); and two connections synchronized so a saved-search check commits between export's search and snapshot reads produce an export with an unchecked search and its snapshot.
- Proof: outside-in CLI cases: missing database gives an empty export and success; readable database gives its rows; inaccessible path gives the storage error and non-zero exit. A two-connection case shows export matches either the before or the after state.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from, export state: `release/notes.md:71`, `crates/biomcp/src/saved.rs:368–374`, `crates/biomcp-query/src/store/saved/store.rs:340–342,464–486` and `crates/biomcp-query/src/store/saved/snapshot.rs:74–87,122–163`.
- Starts from, path check: `crates/biomcp/src/config.rs:549–554`, `crates/biomcp/src/saved.rs:308–310,368–374,519–522` and `crates/biomcp-query/src/store/saved/preview.rs:19–23`.

## Keeps

- Keeps: the export format and the existing readers, reused inside the transaction; empty export for a genuinely absent database.

## Defers

- Defers: nothing.

## Changes

- Changes: saved export in `crates/biomcp/src/saved.rs` and `config.rs`, the saved store readers in `crates/biomcp-query/src/store/saved/`, and the saved-work cases.
