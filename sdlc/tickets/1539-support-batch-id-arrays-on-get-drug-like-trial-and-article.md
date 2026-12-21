# 1539 — Support batch id arrays on get drug like trial and article

Status: COMPLETE.
Landed: 955d11c717da1b0f7c12694fd640c6e7f143688b

## Outcome

`get drug` accepts an array of drug identifiers (`id: [...]`, matching `get trial` and `get article`) with bounded reply bytes and pagination, letting agents fetch multiple drugs or FDA applications in a single call instead of dozens of scalar calls.

## Why

During the 1.0 persona review (`aa3b57a7`), 90 single-item `drug get` calls were needed across 6 cases (51 in one pharmacovigilance case alone) because `crates/biomcp-types/src/drug/query.rs` accepts only scalar `input: Text` (internal `NativeDrugId::LabelBatch` only parses comma-separated label IDs and is not exposed as array `id: [...]`).

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 / 1.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Design batch `drug get` together with the ~16–18 KiB reply byte cap so batched drug reads never trigger MCP client truncation, keeping scalar `id: "..."` fully supported.

## Starts from

- `crates/biomcp-types/src/drug/query.rs`
- `crates/biomcp-query/src/drug/`

## Keeps

Full backwards support for scalar `get drug ID`, per-source quotas/attribution, and CLI/MCP parity.

## Proof

Outside-in CLI and MCP tests fetch multiple NDAs/drugs in one `get drug` call with bounded reply size and verify exact parity with individual lookups.

## Defers

Scheduled for **1.0.1 / 1.1 (after 1.0)**.
