# 1328 — hosted-saved-refusal-names-real-route

Status: COMPLETE.
Landed: 1e90957271258e8600f87f1cc3ea83e71bbd988e

Milestone: 10

Depends on: 1303

## Outcome

When an MCP server has no saved-work folder, the `saved` refusal names no route that server lacks: it does not suggest the typed `saved` tool unless that server offers it.

## Why

The 1303 review (2026-11-30) found `McpSaved` ("use the saved tool in typed MCP mode or run biomcp saved from the command line") is also sent by a hosted server started without `--saved-folder`, which offers no `saved` tool, so the reply points at a step that can't work (the rule 1282 enforces for next steps).

## Proof

- Proof: outside-in MCP case: a hosted server without a saved-work folder refuses `saved` with text that names no `saved` tool; a typed server with a saved-work folder keeps the current guidance.

## Starts from

- Starts from: `crates/biomcp/src/command/mcp_policy.rs` (`saved_refusal`), `crates/biomcp-types/src/response/error/messages.rs`, `tests/cases/mcp/cli-only-commands.yaml`.

## Keeps

- Keeps: hosted mode refuses saves without a verified account; the error schema changes only by the message text it needs.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp/src/command/mcp_policy.rs`, error messages and schema, MCP cases.
