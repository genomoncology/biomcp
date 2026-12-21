# 1441 — only-narrows case makes no network call

Status: COMPLETE.
Landed: e6cfd8e5cc98b9df25fdd77f59209aa72f0541d3

## Outcome

The case `mcp-hosted/exclude/only-narrows` makes no network call and passes on a loaded build machine: its server turns off every source its calls would otherwise reach, as the other cases in the same file do.

## Why

It failed with "Tool deadline exceeded" in four landing gates on 2026-12-09 (j59961, j59963, j60105, m5:61), always under load, never because of the change under test. `only_narrows()` in `crates/biomcp/tests/runner/declared_use/exclusions.rs` starts its server with `disable_sources: ["clinpgx"]` only, then calls `get pgx --gene DPYD`; since ticket 1427 that call resolves the gene through HGNC, so the test reaches the live HGNC service with no stub. `clinpgx_server()` in the same file already turns HGNC off for this reason. A gate case that depends on a live service is a flake and hides real failures.

## Starts from

- Starts from: `only_narrows()` and `clinpgx_server()` in `crates/biomcp/tests/runner/declared_use/exclusions.rs`; the `get drug DDInter9001 interactions --source ddinter` call in the same case (confirm it reads only local data). Check the other cases in `crates/biomcp/tests/runner/declared_use*` for the same pattern: a configured server that leaves a source on that its call reaches.

## Keeps

- Keeps: what the case proves (a request's source list only narrows the server's exclusions and never widens declared use); every deadline and limit unchanged.

## Proof

- Proof: run the case with outbound network blocked for the test process (or with HGNC pointed at an unreachable proxy) and show it passes, and that it fails on main the same way; the fast check; the docs check.