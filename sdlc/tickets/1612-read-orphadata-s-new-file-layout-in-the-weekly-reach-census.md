# 1612 — Read Orphadata's new file layout in the weekly reach census

Status: COMPLETE.
Landed: 0565d646f0a4a1f6aaa2fd03b8860811958f8fa9

## Why

Orphadata's December files use a new layout. BioMCP reads it since `f3c309c85`, but the weekly reach census still looks for the old element names, so it finds no disorders and fails every Orphadata group. The alarm is false, and it hides any real loss of reach.

The new files also total 38.4 MiB. That is over the 32 MiB limit for an automatic first download, so a fresh install must run `biomcp sync orphadata` before its first prevalence read. The reply already says so; the documentation names only GTR as a source over the limit.

## Build

- `scripts/reach_census_providers.py`: count a disorder's prevalence and age-of-onset records in both layouts, as the product does.
- A test that gives the census each layout and expects the same groups.
- `docs/cautions.md`: name Orphadata beside GTR.

## Done when

- The census test passes for both layouts.
- A live census of Orphadata reaches all 22 recorded groups at their floors.
