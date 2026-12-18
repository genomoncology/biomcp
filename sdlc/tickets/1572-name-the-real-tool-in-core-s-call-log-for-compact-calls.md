# 1572 — Name the real tool in core's call log for compact calls

Status: COMPLETE.
Landed: ed282cf77c618e07fabec21eefa8fa8fae7ab534

## Outcome

Core's hosted `mcp_call` log line names the real tool for compact calls, and `search_tools` by its own name.

## Why

Found building biomcp-hosting 0171. `crates/biomcp/src/mcp/http/logging.rs` `line` accepts `params.name` only when the typed catalog serves it, so every `call_tool` and `search_tools` request logs as `unknown`. Compact is the hosted default for 1.0, and the privacy page says this log records the tool name.

## Decisions

- PM decision 2026-12-18: for `call_tool`, log the inner name when the typed catalog serves it, else `unknown`. Never log a name as sent.

## Proof

- An HTTP server case logs `trial` for a compact `trial` call, `search_tools` for a definition lookup and `unknown` for an unknown inner name, with no request text in any line.

## Defers

- Nothing.
