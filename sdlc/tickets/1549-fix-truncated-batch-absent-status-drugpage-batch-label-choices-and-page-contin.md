# 1549 — Fix truncated batch absent status, DrugPage batch label choices, and page-continuation fidelity

Status: COMPLETE.
Landed: a993d867f022aac4149feed480c64069df7604eb

## Outcome

1. Truncated `get trial` and `get drug` batches with deferred/pending IDs never report `status: "absent"` or exit `1` when returned items missed; individual misses are preserved while pending IDs remain accounted for.
2. `get drug` batches support `DrugPage` label-choice replies (e.g., `get drug NDA021748 NDA216340 label --source openfda-label` when an application has multiple labels) in both schema and handler over CLI and MCP instead of aborting the batch.
3. Following a batch `page` continuation preserves the original request: CLI `--config` and `--disable-sources` stay intact, inferred MyChem stays implicit (preserving automatic ChEMBL fallback for antibody names like `pembrolizumab`), and typed stdio MCP keeps runnable drug and trial `page` steps with `--fresh`.

## Why

Independent pre-release review on `b1f474581` found three High-severity batch and pagination bugs:

1. **False `absent` on a truncated batch:** `crates/biomcp-query/src/trial/get.rs:62-69,517` and `crates/biomcp/src/command/drug_batch.rs:76-98` compute overall batch status from returned items only. With `trial_batch_bytes=4096`, `get trial NCT01811710 NCT02296125 locations --limit 200` returns the miss and defers the 170-site hit, then settles to `status: "absent"` / exit `1` even though exit `1` means **every** ID is missing (`site/src/content/docs/reference/envelope.md:32`).
2. **Label choice aborts the drug batch:** `get drug NDA021748 NDA216340 label --source openfda-label` gets a `DrugPage` label choice for `NDA021748` (`tests/cases/drug/label-application.yaml:39-56`), which `crates/biomcp/src/command/drug_batch.rs:291-292,323-327` rejects and aborts the whole batch.
3. **Following a page changes the request:**
   - `crates/biomcp/src/command/drug_batch.rs:163-180` drops CLI `--config` and `--disable-sources` on `next` continuations, potentially re-enabling excluded sources.
   - `crates/biomcp/src/grammar/rewrite.rs:127-142` makes inferred MyChem explicit (`--source mychem`), breaking ChEMBL recovery for `pembrolizumab` (`tests/cases/drug/antibody-name-recovery.yaml:6-15,42-48`).
   - `crates/biomcp/src/mcp/typed/followups.rs:33-37,229-232` drops drug and trial `page` steps carrying `--fresh` in typed stdio MCP.

## Decisions

- PM decision (2026-12-16): Fix all three batch/pagination defects together in one clean, independently reviewed ticket and re-cut the 1.0.0 schema baseline once:
  - In `trial/get.rs` and `drug_batch.rs`, when `remaining` (deferred IDs) is non-empty, never settle the batch envelope to `Status::Absent` / exit `1`; keep individual item `absent` statuses intact and account for pending IDs honestly (e.g., `Status::Complete` / `Status::Partial` matching batch conventions, exit `0`, never exit `1`).
  - Add `DrugPage` support to `DrugBatchBody` (`biomcp.drug-batch/1`) and `drug_batch.rs` so label-choice replies return cleanly as batch items alongside single-label items.
  - Preserve CLI `--config` and `--disable-sources` (and other policy globals) on `drug_batch` `next` continuations, keep implicit default source unmaterialized in `grammar/rewrite.rs` so ChEMBL fallback works across continuations, and allow `--fresh` on drug/trial `StepKind::Page` continuations in typed stdio MCP (while keeping hosted MCP `--fresh` refusal intact).

## Starts from

- `crates/biomcp-query/src/trial/get.rs`
- `crates/biomcp/src/command/drug_batch.rs`
- `crates/biomcp-types/src/drug/batch.rs`
- `crates/biomcp/src/grammar/rewrite.rs`
- `crates/biomcp/src/mcp/typed/followups.rs`

## Keeps

Scalar `get trial` and `get drug` contracts, 16 KiB default byte caps, hosted MCP `--fresh` refusal, and CLI/MCP parity.

## Proof

Outside-in CLI + MCP tests verify:
1. Truncated `get trial` and `get drug` batches in **both orders** (`[miss, deferred-hit]` and `[hit, deferred-miss]`) never return `status: "absent"` or exit `1` while preserving individual item misses and retrieving deferred hits via `follow: page`.
2. `get drug NDA021748 NDA216340 label --source openfda-label` returns both items (label choice + label) over CLI and MCP without aborting.
3. Following a drug batch `page` preserves `--config` and `--disable-sources` (excluded source stays disabled), preserves implicit-source ChEMBL recovery for `pembrolizumab`, and keeps runnable `--fresh` drug and trial `page` continuations in typed stdio MCP (while hosted MCP still strips/refuses `--fresh`).

## Defers

None — blocks 1.0 release.
