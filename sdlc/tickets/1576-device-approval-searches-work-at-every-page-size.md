# 1576 — Device approval searches work at every page size

Status: COMPLETE.
Landed: 0a1e74e781ee118eaaacf5542cf998832179b575

## Outcome

A search of FDA device approvals (PMA) by decision date works at every allowed page size.

## Why

On dc7a0b3e9, 2026-12-18, `biomcp search diagnostic --source fda-pma --decision-from 2026-11-01 --limit 50` exits 4 with `reason: bad-reply`. Limits 10 and 25 succeed with 187 matches. `--decision-from 2026-12-01 --limit 50` fails the same way. openFDA answers the same date range at limit 50 with a normal 117 KB body, so one of records 26 to 50 is probably being refused. That is a guess; find the record and field first.

## Starts from

- `crates/biomcp-adapters/src/fda_pma/`.

## Decisions

- PM decision 2026-12-18: one odd record must not fail the page. Keep the good rows and name the refused record in `problems`, as other openFDA sources do. If the field is simply typed too strictly, type it as FDA publishes it.
- Also make the `--supplement` error on `get diagnostic` say which supplements exist or which command lists them.

## Keeps

- The publisher date notice, and a failure when the reply as a whole is unreadable.

## Proof

- A recorded case of the failing page, and a unit test for the offending field.

## Defers

- Nothing.
