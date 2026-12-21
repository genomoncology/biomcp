# 1390 — suspect-search-too-broad-is-not-absent

Status: COMPLETE.
Landed: 49a226c436ce405bb05e9a0956ec79b241ead750

Milestone: 10

## Outcome

A FAERS suspect-role search that matches more candidate reports than it can check is not reported as `absent`. The reply says it was refused as too broad (a refusal or `partial` status, not a finding of no reports), gives the matching candidate total if FAERS reported one, and its `next` is a runnable narrower call (the same search with a receipt-date window that fits the 100-candidate check, in CLI and typed form). The stderr line no longer says "Check the identifier or search terms". Brand and generic names keep behaving the same.

## Why

Marketing found on 2026-12-03, with 0.9.3, that `Brukinsa` (zanubrutinib) filtered to suspect reports gave a total of 4,515 but no rows (pm mail m43248, forwarded by Jarvis). On the frozen 1.0 core 4d6b51253 brand and generic now behave the same, but both broad searches (`search adverse-event Brukinsa --drug-role suspect`, and with `--received-from 2025-01`) reply `status: absent` with the FAERS source `skipped: out-of-scope`, stderr "Check the identifier or search terms", and `next: null`. Only a guidance notice says the check is capped at 100 candidates. An agent reading the status would report that the drug has no suspect reports. A ten-day window (`--received-from 2026-09-01 --received-to 2026-09-10`) returns 34 reports for both names.

## Proof

- Proof: on main, the broad Brukinsa suspect search replies `absent` with no `next`; after the fix it is a refusal or partial naming the cap, with a runnable narrower `next`, CLI JSON and typed MCP.
- Proof: the narrow-window search still returns its reports, and brand and generic give the same totals.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: the FAERS suspect-role status, refusal text and next call, and their cases.
