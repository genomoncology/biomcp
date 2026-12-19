# 1581 — Say how current a source is when a search finds nothing

Status: COMPLETE.
Landed: 8ec9bd96b4d779a3cd01e31a80518ef6e0507161

## Outcome

A search that finds nothing still says how current the source is, so a reader can tell "FDA has none" from "our copy stops earlier".

## Why

On aa6b60a6f, `search diagnostic --source fda-pma --decision-from 2026-12-01` gives `Publisher dataset date: 2026-12-07`. The same search from 2026-12-08 returns `complete`, total 0, and no date at all. A reader takes that as "FDA approved nothing since December 8", when the data ends on December 7. `--source fda-510k --decision-from 2026-12-17` and `search adverse-event Soliqua --exact-term --reaction "optic ischaemic neuropathy"` also return 0 with no date.

## Starts from

- `crates/biomcp-fetch/src/data_age.rs`, and the openFDA empty-result path.

## Decisions

- PM decision 2026-12-18: every source that states a publisher date on a match states it on an empty result. openFDA answers an empty search with HTTP 404 and no date; find the date another way within the existing request limits, such as the last date seen for that dataset or one small request. If it cannot be learned, say the dataset date is unknown.
- When the asked date range starts after the dataset date, say so plainly in the notice.

## Proof

- Cases for a match, an empty result, a range past the dataset date, and a date that cannot be learned, for `fda-pma`, `fda-510k` and `faers`.

## Defers

- Refresh schedules.
