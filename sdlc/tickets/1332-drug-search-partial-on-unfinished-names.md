# 1332 — drug-search-partial-on-unfinished-names

Status: COMPLETE.
Landed: 2b3efbcf92abb09872a1c49a6259daf29ecd9829

Milestone: 10

Depends on: 1276

## Outcome

`search drug <name>` returns `partial` with an `incomplete` entry when a drug-name lookup did not finish, as `search adverse-event` does after 1276; and a syncing or stale name-lookup row stays in `sources` when a later name source answers, as a failed one does.

## Why

The 1276 review (2026-11-30) found drug search's name widening (`crates/biomcp-query/src/drug/widen.rs`) receives the shared lookup's `failed` flag and ignores it, so a drug search whose name lookup did not finish still reads `complete`; and `search_names.rs` keeps only `Failed` rows when a later source answers, so a syncing or stale row would vanish.

## Proof

- Proof: outside-in case on recorded replies with an authored name-lookup outage: `search drug` returns `partial`, the `incomplete` entry and the failed lookup row, on the CLI and MCP typed; the case fails on the old code.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/widen.rs`, `crates/biomcp-query/src/drug/search_names.rs` (`gather`), `tests/cases/adverse-event/faers-unfinished-names.yaml` as the pattern.

## Keeps

- Keeps: a disabled source never makes the search partial; searches whose lookups finished stay `complete`.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/drug/`, drug search cases.
