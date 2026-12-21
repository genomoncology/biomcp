# 1272 — device-recall-get-reads-enforcement

Status: COMPLETE.
Landed: 9880adb6c37f4aa585902cc43fdfd0bce12e4be8

Milestone: 10

## Outcome

`get diagnostic <recall number> --source fda-device-recall` for a recall held only in the enforcement dataset returns that enforcement record and says the recall record is missing; it never answers `absent` for a number the search offered.

## Why

Finding F10 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): a suggested call answers "nothing there".

## Evidence

- `biomcp search diagnostic --source fda-device-recall --classification "Class I" --limit 50` says 3 of 50 rows have no recall record and offers `get diagnostic Z-0409-2027 --source fda-device-recall` first; that call is `absent`, source `ok`, no notice (j50388). These are the newest Class I recalls.
- Cause: `crates/biomcp-adapters/src/fda_device_recall/mod.rs` reads only the recall dataset on `get`; the enforcement lookup runs only after a recall record is found.
- FDA sources are reached only through BioMCP; never fetch FDA sites directly.

## Proof

- Proof: Outside-in case on recorded replies: the offered `get` for an enforcement-only recall returns its record with a notice; a recall with both records is unchanged.

## Starts from

- Starts from: `crates/biomcp-adapters/src/fda_device_recall/mod.rs`.

## Keeps

- Keeps: Recalls with a recall record.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/fda_device_recall/`, diagnostic cases.
