# 1281 — ema-veterinary-out-of-scope

Status: COMPLETE.
Landed: 5bfa49ce56ffa34d33728c9492c698d4ec12ef00

Milestone: 10

## Outcome

EMA veterinary products (`EMEA/V/C/…`) are out of scope: on every EMA route the reply says so, and no reply offers a next step to one.

## Why

Finding F13 (EMA veterinary IDs) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md).

## Evidence

- `biomcp get drug Kexxtone regulatory --source ema` offers `get drug EMEA/V/C/000131 --source ema`; EMA IDs of that form return `failed` with a `--fresh` step that fails again (j50372). EMA's file holds 400 of them (14.5%).
- PM decision (2026-11-30, owner ruling relayed by the coordinator): EMA veterinary products are out of scope, and the reply says so.

## Proof

- Proof: Outside-in cases on recorded replies: `get drug EMEA/V/C/000131 --source ema` returns a scope refusal (not `failed`, no `--fresh` step); `get drug Kexxtone regulatory --source ema` offers no step to a veterinary ID.

## Starts from

- Starts from: The EMA adapter (`crates/biomcp-adapters/src/ema/`) and its drug routes.

## Keeps

- Keeps: Human-health EMA products.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/ema/`, drug cases.
