# 1407 — drug-name-tie-prefers-exact-name

Status: COMPLETE.
Landed: b4b909bc33bd7e2e0b0e4976d0780aac8bd7d7ef

Milestone: 10

## Outcome

`biomcp get drug dilevalol` opens the MyChem record named DILEVALOL (SGUAFYQXFOLMHL-ACJLOTCBSA-N), not DILEVALOL HYDROCHLORIDE (WQVZLXWQESQGIF-WJKBNZMCSA-N). When MyChem gives two name matches the same score, the record whose own name equals the asked name wins over a salt or other record that only lists it as a synonym. The salt stays offered as an alternative.

## Why

The weekly reach census failed on 2026-12-06 (j55624, rerun j55637): withdrawn ChEMBL drugs reached 7 of 8 through MyChem. MyChem scores both dilevalol records 26.007, and BioMCP picked the hydrochloride, whose names do not include "dilevalol". Asking for a drug by its exact name gives a different substance's card: the same-question kind of bug 1405 set out to stop.

## Proof

- Proof: a `same-question` case from saved MyChem replies where `get drug dilevalol` and `get drug DILEVALOL` open SGUAFYQXFOLMHL-ACJLOTCBSA-N and list the hydrochloride as an alternative. It fails on 6beb6d56c. `make weekly-reach-census` (or `--source mychem`) returns to 8/8 for withdrawn.

## Starts from

- Starts from: the drug name ranking in `crates/biomcp-query/src/drug/` (`name_fit.rs`, `name_gather.rs` and the "highest MyChem score among name matches" ranking), 1405's salt-form widening, and the census check in `scripts/weekly_reach_census.py` `chembl_molecules`.

## Keeps

- Keeps: salt names still open their salt record (CLOMACRAN PHOSPHATE opens SKKDWRIEPIZVOR-UHFFFAOYSA-N), brand to single substance, all same-question cases, and the reply byte ceilings.

## Defers

- Defers: nothing.

## Changes

- Changes: the drug name ranking code, one same-question case with its saved replies.
