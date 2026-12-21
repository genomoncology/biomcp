# 1261 — census-section-failure-is-outage

Status: COMPLETE.
Landed: 2364b20f972a18990d110b21cf3c9097e712c9f3

Milestone: 10

## Outcome

In `make weekly-reach-census`, a sampled record whose check misses while the source behind the checked section failed (BioMCP reply `partial`, exit 0, the section or its source row in a failed state) is reported as a source outage, not counted as unreached; a record whose check passes counts as reached even when an unrelated source in the reply failed.

## Why

The census must never read "BioMCP could not look" as "the record is not there", the same mistake ticket 1259 fixed for whole-reply failures (exit 4).

## Evidence

- Found in the review of ticket 1259: a section read whose source fails for a reason not on the census's retry list comes back `partial`, exit 0, and the probe sees no data, so the record counts as unreached. The ChEMBL targets and indications checks and the Open Targets indications check read one section this way.
- PM decision (2026-11-29): an outage is decided per check, only when that check missed. A blanket rule on any failed source in a partial reply was tried in 1259's review and removed, because a drug lookup consults extra name sources whose failure has nothing to do with the checked section (j49881).

## Proof

- Proof: `scripts/test_weekly_reach_census.py` cases that fail before the change: a check that misses on a `partial` reply with its section's source failed is reported as an outage; the same reply with the check passing counts as reached; a miss with every relevant source `not-found` stays a miss.
- Proof: one `make weekly-reach-census` run through `pm job` passes with every floor unchanged.

## Starts from

- Starts from: `scripts/reach_census_common.py` (`Census.reply`, `read_reply`, `sample_rows`), the section-reading probes in `scripts/reach_census_providers.py`, and `scripts/test_weekly_reach_census.py`.

## Keeps

- Keeps: every floor in `scripts/weekly_reach_floors.json`; 1259's exit-4 rule and named protein scope refusals; polite request rates; no source keys printed; FDA sources reached only through BioMCP.

## Defers

- Defers: nothing.

## Changes

- Changes: `scripts/reach_census_common.py`, `scripts/reach_census_providers.py`, `scripts/test_weekly_reach_census.py`.
