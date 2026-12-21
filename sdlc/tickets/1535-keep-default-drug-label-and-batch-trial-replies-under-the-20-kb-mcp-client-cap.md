# 1535 — Keep default drug label and batch trial replies under the 20 KB MCP client cap

Status: COMPLETE.
Landed: eea3cf2d5d0321cb6e1edbb82dd384106ee39a8a

## Outcome

Default `openfda-label` excerpts and section-only batch `get trial` replies stay under a configurable ~16–18 KiB cap (below typical ~20.5 KiB MCP client truncation limits) without omitting required clinical facts, preventing client truncation and single-record re-read storms.

## Why

During the 1.0 persona review (`aa3b57a7`), 6 wasted re-read calls and ~60 KB of discarded payload occurred when a 7-trial batch `get trial ... flow` reply (44,095 B, repeating ~9.6 KB of full `card` metadata + `brief_summary`) and a 26,941 B label reply (`LABEL_BYTES = 28 KiB` in `crates/biomcp-query/src/context.rs`) exceeded the ~20.5 KB MCP client truncation cut.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Revisit the 2026-11-13 `0884` `LABEL_BYTES` default to lower it to ~16 KiB (configurable), omit redundant full `card` prose on section-only batch `trial get` calls (preserving IDs, titles, and requested sections), and bound batch reply bytes with clean pagination/continuation hints.

## Starts from

- `crates/biomcp-query/src/context.rs` (`LABEL_BYTES`)
- `crates/biomcp-query/src/trial/get/`

## Keeps

All clinical facts intact, full data reachable via pagination/continuation, and configurable limits with defaults.

## Proof

Outside-in tests verify a 7-trial `flow` batch reply and default label reply stay under the ~18 KiB budget while preserving all requested facts and clean continuation steps.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
