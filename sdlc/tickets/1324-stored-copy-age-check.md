# 1324 — stored-copy-age-check

Status: COMPLETE.
Landed: feb3defb87541586d7726a0ddc7ffedbc85ef698

Milestone: 10

Depends on: 1323

## Outcome

A check run by the census or the nightly live check fails, naming the source and the copy's date, when a stored bundle that hosted mode allows is older than that source's refresh period.

## Why

The live hosted HGNC copy dated from 2026-11-03 and nothing flagged it; a stale hosted copy must fail a check, not wait for someone to ask (coordinator, 2026-11-30, from Ian's question about stale hosted data).

## Proof

- Proof: the check fails on a store holding a hosted-allowed bundle older than its refresh period and passes when every hosted-allowed bundle is within it; sources hosted mode excludes are not checked.

## Starts from

- Starts from: `scripts/nightly_live_check.py`, `scripts/weekly_reach_census.py`, the bundle retrieved dates and refresh periods read by `crates/biomcp-fetch/src/data_age.rs`, ticket 1323's allow-list.

## Keeps

- Keeps: every existing census floor and nightly check; refresh periods are the sources' declared ones, never lengthened to pass.

## Defers

- Defers: wiring the check to hosting's alarm goes to the hosting team with 1323.

## Changes

- Changes: `scripts/` (nightly or census check and its tests), matching docs.
