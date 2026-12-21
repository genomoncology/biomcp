# 1616 — Keep the recorded drug-name answers as a test

Status: COMPLETE.
Landed: 682e8153c69134ce4a2632fe20d066f550f8943e

## Outcome

The 1,058 drug-name calls gathered for ticket 1608 stay as a test, so any later change to drug names is judged against today's answers. 1.0 ships with today's handling.

## Why

Ian, 2026-12-20, paused 1608 until after 1.0: "I'm fine with that decision around the design. Go ahead and pause that ticket." The table is finished and cost most of the work so far.

## Build

- The table, its test and the two scripts from the 1608 branch at `579a5ae0e`, before its first rewrite step. No product change.
- The 391 rows with public recordings run with the ordinary cases. The others need private recordings and are skipped without them.
- Mark 1608 and its design paused, record what the local-table trial found, and take 1608 out of the 1.0 plan.

## Proof

- The test passes on the landing tip, and changing one expected name makes it fail and name the row.
