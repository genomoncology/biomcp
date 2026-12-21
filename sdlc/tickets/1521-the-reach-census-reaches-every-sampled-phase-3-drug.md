# 1521 — The reach census reaches every sampled phase-3 drug

Status: COMPLETE.
Landed: 56a79dde33c9d61f2e8a32954cce0d3c9a9f9b90

## Outcome

The weekly reach census reaches 8 of 8 for `mychem/phase-3` again: the one sampled phase-3 drug it misses is either reached by BioMCP after a product fix, or the census probe is corrected if the probe is what misses it.

## Why

The census class `mychem/phase-3` reached 7 of 8 on main fea1e18 (scheduled run, 2026-12-13 early morning) and again on main 5102bde (2026-12-13 evening); a run in between failed on a MyChem HTTP 500. The sample is seeded, so it is the same 8 records each time. A drug BioMCP cannot reach would be a wrong or empty answer for users; a probe gap would not.

## Starts from

`scripts/weekly_reach_census.py` and `scripts/reach_census_providers.py` (the MyChem classes and their probe), `scripts/reach_census_common.py` (`offsets`, `sample_rows`).

## Decisions

- PM decision 2026-12-13: first name the missed record and why it is missed, and tell the PM before changing code. If BioMCP's reply is wrong or empty for it, fix the product with a case; if the probe misreads a correct reply, fix the probe with a unit test. The floor stays 8 of 8.

## Proof

A case or unit test that fails before the fix; then a census run of the MyChem source alone reaching 8 of 8 for phase-3.

## Defers

Nothing.
