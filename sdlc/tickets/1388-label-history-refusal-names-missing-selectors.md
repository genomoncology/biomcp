# 1388 — label-history-refusal-names-missing-selectors

Status: COMPLETE.
Landed: f16925550d78375a2d8b1b331ecbeb85c9e003b3

Milestone: 10

## Outcome

When a label-history request is refused, the error names what is actually missing (the required text search and label section) rather than an option the caller supplied correctly (`--decision-from`), and its `next` call is runnable and matches its own wording: a `next` that says it uses `boxed_warning` uses `boxed_warning`.

## Why

In the 1.0 confirmation round, Sol's pharmacovigilance case (pv-2) calls 12–14 used decision dates without the mandatory text search and label section, and the error blamed `--decision-from`; calls 24–26 succeeded with the same dates once the two missing selectors were given. Sol's regulatory-affairs case (ra-3) call 25 said its `next` used `boxed_warning` and then supplied `indications_and_usage`. Evidence: BioMCP-Eval `sdlc/records/2026-12-03-frozen-core-confirmation.md`.

## Proof

- Proof: on main, the recorded pv-2 request is refused naming `--decision-from`, and the ra-3 `next` contradicts its text; after the fix the error names the missing selectors and the `next` matches, CLI and typed MCP.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: the label-history refusal text and next-call builder, and their cases.
