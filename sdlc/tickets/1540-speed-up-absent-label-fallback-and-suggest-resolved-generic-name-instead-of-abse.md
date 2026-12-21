# 1540 — Speed up absent-label fallback and suggest resolved generic name instead of absent brand

Status: COMPLETE.
Landed: 52060addd74c354e29601b579e5465ecafbb6d6f

## Outcome

Withdrawn or unlabelled brand-name lookups return `absent` promptly instead of cascading for 10–15 seconds across auxiliary sources, and their fallback `next` hint suggests searching `openfda-label` by the resolved generic name rather than repeating the absent brand name.

## Why

During the 1.0 persona review (`aa3b57a7`), 4 withdrawn oncology drugs took 54.6s total (9.4s–15.9s each) before returning `absent`, and `crates/biomcp-query/src/drug/aliases/label_fallback.rs` suggested re-searching `openfda-label` for the same absent brand name instead of the resolved generic name.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Bound the absent-label fallback cascade cleanly and point the `next` search hint at the resolved generic name whenever one is known.

## Starts from

- `crates/biomcp-query/src/drug/aliases/label_fallback.rs`

## Keeps

Honest `absent` reporting for unlabelled drugs and accurate generic-name resolution without conflating brands with unrelated products.

## Proof

Outside-in replay tests on withdrawn brand-name fixtures verify the `next` hint uses the resolved generic name and completes without cascading unnecessary auxiliary calls.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
