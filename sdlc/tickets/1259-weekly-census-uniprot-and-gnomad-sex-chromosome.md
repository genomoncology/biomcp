# 1259 — weekly-census-uniprot-and-gnomad-sex-chromosome

Status: COMPLETE.
Landed: b507daf16f084d1bec242ca8af828906ce742bf2

Milestone: 10

## Outcome

`make weekly-reach-census` measures every recorded UniProt class and reaches each gnomAD sex-chromosome other-small-variant class at or above its recorded floor, with every floor unchanged.

## Why

The scheduled weekly census (pm job j49728, main 17d1833d7, 2026-11-29) failed: three UniProt classes went unmeasured, and two gnomAD classes fell below their floors.

## Evidence

From `pm job log j49728 --all`:

- `FAIL uniprot: census incomplete (BioMCP rejected census arguments)`, so `uniprot/mouse`, `uniprot/reviewed-human-no-gene` and `uniprot/unreviewed-human` were not measured. `uniprot/reviewed-human` reached 8/8.
- `gnomad/sex-chromosome/other-small-variant/exome-only`: 4/8 against floor 8/8 (169 in class).
- `gnomad/sex-chromosome/other-small-variant/genome-only`: 0/8 against floor 2/8 (14 in class).
- `joint` in the same family reached 3/8; the sex-chromosome SNV classes reached 8/8.

## Proof

- Proof: the cause of each failure is named as the census script, a BioMCP change since ticket 1241 recorded the floors, or an upstream change, with the request and reply that show it.
- Proof: an outside-in case or census script test that fails before the fix, at the layer that owns the cause.
- Proof: one `make weekly-reach-census` run through `pm job` from the fixed branch passes with the recorded floors unchanged.

## Starts from

- Starts from: `scripts/weekly_reach_census.py`, `scripts/reach_census_providers.py`, `scripts/reach_census_common.py`, `scripts/test_weekly_reach_census.py`, the floors recorded by ticket 1241, and the BioMCP UniProt protein search and gnomAD variant population paths.

## Keeps

- Keeps: every recorded floor; polite request rates; no source keys printed; FDA sources reached only through BioMCP.

## Defers

- Defers: a class that cannot be reached because the upstream source no longer serves it goes to a new ticket with its witness, and its floor still stays until Ian rules.

## Changes

- Changes: `scripts/*census*`, and the BioMCP code that owns the cause.
