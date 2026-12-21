# 1534 — Clarify approvals document_id accepts only FDA letter IDs

Status: COMPLETE.
Landed: 35706a1d03788587d33dd00bb36babca481919de

## Outcome

Drugs@FDA `approvals` replies and the `get drug` schema clearly distinguish FDA Letter `document_id`s from Label PDFs so callers no longer pass Label PDF IDs to `document_id` and receive `partial` refusals.

## Why

During the 1.0 persona review (`aa3b57a7`), 7 wasted `partial` calls + 1 full turn came from an agent passing Label PDF IDs from `application_docs` to `approvals --document-id`, because `next.options` advertised `"document_id": "<TEXT>"` without saying Letter-only (`crates/biomcp-query/src/drug/drugsfda/letter.rs` only reveals Letter-only after refusal).

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Update `next.options` on `approvals` replies (e.g. `"<LETTER_DOC_ID>"` or explicit Letter-only hint) and `crates/biomcp-types/src/drug/query.rs` `document_id` doc description so both CLI and MCP callers see Letter-only upfront.

## Starts from

- `crates/biomcp-query/src/drug/drugsfda/letter.rs`
- `crates/biomcp-types/src/drug/query.rs`

## Keeps

Existing Drugs@FDA approval letter fetching, error handling, and CLI/MCP schema compatibility.

## Proof

Outside-in CLI/MCP tests verify the `approvals` `next` hint and schema description state Letter-only IDs; passing a Label ID still returns a clear refusal naming valid Letter IDs.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
