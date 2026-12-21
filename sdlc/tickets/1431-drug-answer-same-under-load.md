# 1431 — drug-answer-same-under-load

Status: COMPLETE.
Landed: 1ab9fa6153735d24da8516e000e110bc0525d5de
Opened as: 2026-12-09. Release-blocking.

Milestone: 10

## Outcome

A drug name opens the same record with the same status whether it runs alone or under load: `get drug Lexapro` opened escitalopram oxalate `complete` in the full parallel sweep but escitalopram when run alone (1428 review, j59449/j59471). When a deadline cuts the name lookup short, the reply is `partial` with the reason, never a different record called `complete`. The 1428 saved replies are trimmed where a smaller name proves the same rule (the Motrin PM step is ~5.7 MB).

## Why

An answer that depends on timing is a wrong proxy answer (Ian, 2026-12-08).

## Proof

- Proof: a saved-reply case that replays the cut-short lookup and fails on main; the full sweep run twice in parallel with identical drug answers; `make landing-gate`.

## Starts from

- Starts from: the 1420 resolver's deadline handling (`crates/biomcp-query/src/drug/resolver.rs`, `resolve/named.rs`) and `sdlc/records/1420/resolver-design.md`.
