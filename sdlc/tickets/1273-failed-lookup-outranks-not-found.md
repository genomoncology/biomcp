# 1273 — failed-lookup-outranks-not-found

Status: COMPLETE.
Landed: 7789d9f92b4ae0acc66ba603b086c6adf72cc3cd

Milestone: 10

## Outcome

A get that finds nothing while a lookup that could have resolved the name failed reads `failed`, not `absent`, as `docs/cautions.md` says; `absent` (ticket 1262) stays only for replies where every source answered not found.

## Why

Finding F11 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): "not on the list" for a listed medicine, beside a failed lookup row.

## Evidence

- `biomcp get drug lopinavir/ritonavir essential-medicines --source who-eml`: `absent` with `mychem failed rejected`; `"lopinavir + ritonavir"` returns medicine 453 (j50372).
- Cause (weigher): `crates/biomcp-query/src/status.rs` ranks "not found" ahead of "a source failed".
- Do not rewrite the slash text; the no-text-heuristics decision stands.

## Proof

- Proof: Outside-in case on recorded replies: the slash input gives `failed` (exit 4) naming the failed lookup; an all-not-found input stays `absent`, exit 1.

## Starts from

- Starts from: `crates/biomcp-query/src/status.rs`, `docs/cautions.md`.

## Keeps

- Keeps: Ticket 1262's all-not-found rule.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/status.rs`, drug cases.
