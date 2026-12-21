# 1304 — shared-date-parsing

Status: COMPLETE.
Landed: 0c80ef97ab298db64a91f0ad17913fdd0581b39a

Milestone: 10

Depends on: 1267
Depends on: 1271

## Outcome

Month names and `MM/DD/YYYY` dates are parsed by one shared function with one set of year and digit rules.

From 1305: Word splitting and the "same drug name" rule are each defined once and used everywhere.

From 1306: Disease ID shape checks live in one function with one case rule.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1305: Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1306: Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Month names are parsed four times and `MM/DD/YYYY` three times, with different year and digit rules.
- (1305) Four word-splitters and three rules for "same drug name" exist.
- (1305) No text heuristics may be added (decision 2026-10-24); unify, don't extend.
- (1306) Disease ID shape checks appear five times with different case rules.
- Merged from 1305, 1306 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: A unit test of the shared parser over every form the copies accepted; existing cases pass; the copies are gone.
- Proof: (1305) Unit tests of the shared functions; existing cases pass; the copies are gone.
- Proof: (1306) A unit test of the shared check; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep for month-name tables and date patterns.; (1305) find the copies with grep.; (1306) find the copies with grep.

## Keeps

- Keeps: Dates each source returns today.; (1305) Current matches.; (1306) IDs accepted today.

## Defers

- Defers: nothing.

## Changes

- Changes: the date-parsing call sites.; (1305) the call sites.; (1306) the call sites.
