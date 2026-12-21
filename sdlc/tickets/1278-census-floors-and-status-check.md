# 1278 — census-floors-and-status-check

Status: COMPLETE.
Landed: 122c7f1f7bea6532f161b8846470618707e6d79d

Milestone: 10

Depends on: 1264
Depends on: 1267
Depends on: 1269
Depends on: 1273
Depends on: 1275

## Outcome

The weekly census floors stand at measured reach where a fix has landed, and the two ClinVar classes use terms ClinVar knows. The general status check rejects an absence that hides a failed read, an unexplained failure when the reads succeeded, an unexplained skipped request in a complete reply, and a failed operation hidden inside a complete result.

## Why

Finding F19 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md): checks that cannot fail, or that pin the fault as correct.

## Evidence

- 67 of 215 classes have a zero floor and pass at any measured reach. Three FDA classes are zero though their fixes landed and their witnesses answer (`search drug Zarxio --source purple-book`, `get drug Kymriah label --label-section boxed_warning`, `get diagnostic P890003 --source fda-pma`; j50289). Two gnomAD floors stand at 2 of 8 where reach is 13 of 13.
- The two `[0, 0]` ClinVar classes use terms ClinVar does not know; the right term for one, "no classification for the single variant", has 715 records (ticket 1205's second witness).
- `crates/biomcp/tests/runner/status_words.rs` checks `complete` and `partial` only, and of other statuses only that they carry no `incomplete` entry.
- PM decision (2026-11-30, owner ruling relayed by the coordinator): a census floor is raised to the measured level when a fix lands. Raise floors only upward, to what one full census through `pm job` measures; never lower one.
- Order: this extends a check that will surface faults the blocking tickets (1264 to 1275) fix; build it after they land, and fix or ticket each newly failing case rather than exempting it (watch for a proof spiral, `skills/proof-spiral.md`).
- The combined run `j52360` exposed three necessary distinctions. In a health report the probe states are the requested data. A successful source read can still leave an identity or range request unsatisfied, with a specific diagnostic. A confirmed missing input or an explicitly reported exclusion can explain a skipped source. Check the structured evidence for the particular operation and retain a failing control when that evidence is removed.

## Proof

- Proof: `scripts/test_weekly_reach_census.py` and status-check runner tests that fail on the old floors and the four status shapes.
- Proof: One `make weekly-reach-census` through `pm job` passing at the raised floors.

## Starts from

- Starts from: `scripts/weekly_reach_floors.json`, `scripts/weekly_reach_census.py` (`compare()`), `scripts/reach_census_providers.py` (ClinVar terms), `crates/biomcp/tests/runner/status_words.rs`.

## Keeps

- Keeps: No floor lowered; polite request rates; FDA sources only through BioMCP.

## Defers

- Defers: The rest of F19 (help ceilings, `make stress` gaps, ratchet slack, fixture concentration, CIViC floor) is not in this ticket.

## Changes

- Changes: `scripts/weekly_reach_floors.json`, `scripts/*census*`, `crates/biomcp/tests/runner/status_words.rs`.
