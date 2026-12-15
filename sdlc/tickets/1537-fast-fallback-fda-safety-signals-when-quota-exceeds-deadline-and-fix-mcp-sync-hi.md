# 1537 — Fast-fallback fda-safety-signals when quota exceeds deadline and fix MCP sync hints

Status: COMPLETE.
Landed: 5b21edadf92542bbf7ca10b186931b97d7423732

## Outcome

`fda-safety-signals` searches fall back immediately to the bundled copy when the FDA `robots.txt` crawl-delay wait exceeds the call's 8-second deadline (instead of stalling for 8s and timing out), omit misleading `"read the listed unread quarters"` text when `unread_quarters == 0`, and never emit uncallable CLI `biomcp sync` actions in MCP `next` arrays.

## Why

During the 1.0 persona review (`aa3b57a7`), two parallel `fda-safety-signals` searches stalled for 8.09s and 8.11s each (16.2s wasted + 1 retry) because `crates/biomcp-adapters/src/quotas.rs` enforces FDA's 30s `Crawl-Delay` (`FDA_DSC`) inside `fda_signals/decl.rs`'s 8s deadline, and `crates/biomcp-query/src/drug/signals.rs` printed `"read the listed unread quarters"` when 0 quarters were unread plus an uncallable CLI `sync` action in MCP `next`.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Honor FDA's `robots.txt` 30s crawl delay strictly; when the remaining quota wait exceeds the call deadline, immediately serve the bundled fallback honestly (`status: "partial"`, `state: "stale"`). Fix the notice text when `unread_quarters == 0`, and suppress CLI-only `Action::Sync` entries in MCP `next` replies.

## Starts from

- `crates/biomcp-adapters/src/quotas.rs` (`FDA_DSC`)
- `crates/biomcp-adapters/src/fda_signals/decl.rs`
- `crates/biomcp-query/src/drug/signals.rs`

## Keeps

Strict adherence to FDA `robots.txt` crawl delay, honest `partial`/`stale` attribution, and CLI `sync` hints in CLI mode.

## Proof

Outside-in tests verify a second back-to-back `fda-safety-signals` call returns the honest bundled fallback in <1s without stalling 8s, omits the unread-quarters notice when none are unread, and omits CLI `biomcp sync` from MCP `next`.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
