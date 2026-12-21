# 1329 — hosted-surface-case-eagain-under-load

Status: COMPLETE.
Landed: ce6c1ab4bee1427fe6e4f7537b759dbf6d4d04db

Milestone: 10

## Outcome

`mcp-hosted/served-surface-and-source-policy` passes or fails only on the behavior it tests when the whole case binary runs under load on the M5 and Blue; its cause is named first, and a product fault is fixed in the product.

## Why

The 1279 review (2026-11-30) saw this case fail in both Blue whole-binary runs with `Resource temporarily unavailable (os error 11)` (pm jobs j50889 and j50918), a failure outside 1279's two tests. Under the F20 ruling (coordinator, 2026-11-30): name the cause first; change a test's own allowance only if it was measuring machine load; if the product mishandles a temporary resource error (EAGAIN on a socket, spawn or file), fix the product.

## Proof

- Proof: the named cause, with the log line that shows it; the case passes repeated whole-binary runs on Blue; if the cause is in the product, a case that injects the temporary error fails on the old code.

## Starts from

- Starts from: the j50889 and j50918 logs, `tests/cases/mcp-hosted/served-surface-and-source-policy*`, the hosted MCP server's accept and spawn paths.

## Keeps

- Keeps: every limit and assertion of the case; never raise a limit to pass.

## Defers

- Defers: nothing.

## Changes

- Changes: the hosted MCP server or the case's harness, depending on the cause.
