# 1340 — hosted-refresh-period-zero-guard

Status: COMPLETE.
Landed: 73f45f10cb5ef329d49d9fc25b581869dd1c273c

Milestone: 10

## Outcome

The hosted refresh scheduler cannot spin: a bundle whose declared refresh period is zero or "never expires" is either never scheduled or refused at start-up with a clear message, and the 60-second recheck for bundles not yet fetched is a named, configurable default.

## Why

Found in the 1323 review (2026-12-01). The per-bundle refresh period becomes 0 if a bundle declares it never expires, which would make the scheduler loop with no wait. No scheduled bundle does today (all declare days), so nothing breaks yet, but a future declaration would. The recheck for bundles the server does not have yet is a fixed 60 seconds; under the F16 ruling a sync time limit is a configurable default.

## Proof

- Proof: a test with a zero-period declaration shows no spin (not scheduled, or refused at start-up) and fails on the old code; the recheck interval is read from configuration with a documented default.

## Starts from

- Starts from: 1323's scheduler (`refresh_if_due` and the hosted refresh loop), `crates/biomcp-adapters/src/decl/hosted_bundles.rs`, `docs/configuration.md` hosted servers section.

## Keeps

- Keeps: 1323's allow-list, intervals and failure report.

## Depends on

- Depends on: 1323.
