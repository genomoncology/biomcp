# 1352 — use-fully-mapped-civic-live-witness

Status: COMPLETE.
Landed: e302626bf26a641fe480e8669ad05803b793c978

Milestone: 10

## Outcome

The nightly CIViC check uses a known positive public record and verifies that the expected native data was read and mapped.

## Why

Job j52401 failed twice with a successful CIViC read. Evidence EID95 and assertion AID10 each carry two therapies. BioMCP preserves the native claims and correctly marks the common representation partial, as verified in j52402 and j52405 and specified in [the CIViC status ticket](1292-civic-evidence-status-both-routes.md).

## Proof

- Proof: run the replacement command on a fresh store in one public, keyless `pm job`. Verify an expected native CIViC record and that the scheduled check rejects failed reads and missing results. Run the existing nightly check tests.

## Starts from

- Starts from: `scripts/nightly_live_check.py` and the public CIViC reach cases.

## Keeps

- Keeps: partial status for unsupported common mappings, the native claims, and the nightly check’s ability to detect outages.

## Defers

- Defers: expanding the common statement representation for combination therapies.

## Changes

- Changes: the nightly CIViC probe and its expected result.
