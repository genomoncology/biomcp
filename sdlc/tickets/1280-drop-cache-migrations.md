# 1280 — drop-cache-migrations

Status: COMPLETE.
Landed: 99ea7c2b07546d3ce431a177a53bce15f4212046

Milestone: 10

## Outcome

The local cache and store carry no migrations for older versions: an older cache is cleared or rebuilt, as the no-backwards-compatibility decision says, and the code comment claiming the local cache is outside that decision is removed.

## Why

Finding F24 (cache migrations) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md).

## Evidence

- Cache and store migrations for versions 1 to 8 remain, with a code comment that says the local cache is outside the no-compatibility decision (`sdlc/decisions/2026-11-01-no-backwards-compatibility.md`). Start from `crates/biomcp-query/src/store/saved/migrations.rs` and search the cache crates for the rest.
- PM decision (2026-11-30, owner ruling relayed by the coordinator): "No backwards compatibility" covers the local cache, so drop the cache migrations, in this separate small ticket.

## Proof

- Proof: Outside-in case: a store at an older version is cleared or rebuilt with a stated notice and the command then answers; the migration code and its tests are deleted.

## Starts from

- Starts from: `crates/biomcp-query/src/store/saved/migrations.rs` and the cache version handling in `crates/biomcp-fetch/`.

## Keeps

- Keeps: Current-version stores and caches unchanged.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/store/`, `crates/biomcp-fetch/src/`.
