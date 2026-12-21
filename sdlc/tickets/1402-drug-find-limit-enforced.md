# 1402 — drug-find-limit-enforced

Status: COMPLETE.
Landed: fc2126c76d28da833e31b4fb37370863ab15fc6f

Milestone: 10

## Outcome

`get drug NAME --find` takes at most five values, as its help says. A sixth value is a usage error (exit 2) naming the limit, in CLI and typed MCP, instead of running and returning a reply that breaks its own schema.

## Why

Found by the 2026-12-03 eighth docs review: six `--find` values run with exit 0 and the reply then fails its own schema (`get-drug.md:38` documents a maximum of 5).

## Proof

- Proof: six values exit 2 with the limit named; five still work; CLI JSON and typed MCP.
- Proof: `make handoff-check` through `pm job`.

## Changes

- Changes: the `--find` argument check and cases.
