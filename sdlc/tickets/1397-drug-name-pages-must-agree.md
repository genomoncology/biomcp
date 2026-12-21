# 1397 — drug-name-pages-must-agree

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: 7fc70bdda2defd6a799920bbd334d7a5ea35dc8e

Milestone: 10

## Outcome

Whole-set drug name resolution (Drugs@FDA name pages used by `get drug NAME markets`, approvals and ranking) checks that its pages agree before it declares a winner or a count: distinct native application IDs, the same reported total and the same source update date on every page. A repeated ID, a changed total or a changed date makes the reply partial (or unresolved, before a winner is asserted), never `complete`. The openFDA label name walker reconciles its pages using native label record identities. Sorted Drugs@FDA search already has these checks; share them rather than copy them.

## Why

Finding 1 of the [whole-project adversarial review](../records/2026-12-03-adversarial-review-whole-project.md), reproduced on Blue in job j53965: with the three-page lamivudine recording, `get drug lamivudine markets --source drugsfda` said `complete`, 138 matches; replacing the first application on page 2 with the last one from page 1 left totals and page lengths intact and BioMCP said `complete`, 137 matches. Changing only page 2's source date also said `complete`.

## Proof

- Proof: the three arms of j53965 (clean, duplicate ID, changed date) as cases, plus a changed-total arm, in CLI JSON and typed MCP; only the clean arm is `complete`.
- Proof: one-page lookups keep their latency (no extra request).
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: drug name page walking, the shared page-coherence check, and cases.
