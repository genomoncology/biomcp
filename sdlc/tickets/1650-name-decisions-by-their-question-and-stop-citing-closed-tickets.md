# 1650 — Name decisions by their question and stop citing closed tickets

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: housekeeping.

Small fix
Files: crates/biomcp-query/src/context.rs, crates/biomcp-adapters/src/vaers/mod.rs, crates/biomcp-fetch/src/cancellation.rs, crates/biomcp/src/mcp/typed/saved.rs, crates/biomcp/tests/ratchets/adapter_values.rs, crates/biomcp/tests/ratchets/adapter_vocabulary.rs, crates/biomcp/tests/runner/saved_terms.rs, crates/biomcp/tests/runner/typed_schemas.rs, tests/cases/drug/label-history-unread.yaml, tests/replies/disease/orphadata-synthetic/README.md, release/qualification.md, release/workflow.py, sdlc/pm.json, sdlc/tickets/0892-transcript-fit-is-quick-and-leads-on.md, sdlc/tickets/0909-slow-sources-get-their-own-command-budget.md, sdlc/tickets/0912-hosted-calls-honour-slow-source-budgets.md, sdlc/tickets/0917-vaers-rate-limit-says-when-to-retry.md, sdlc/tickets/1066-label-section-change-history.md, sdlc/decisions/2026-10-26-measured-entity-caps-need-no-ask.md, sdlc/decisions/2026-10-27-append-history-to-biomcp.md, sdlc/decisions/2026-11-02-public-rehearsals.md, sdlc/decisions/2026-11-16-review-follow-ups.md, sdlc/decisions/2026-11-18-windows-checks-run-in-github-release-workflows.md, sdlc/decisions/2026-12-20-ian-starts-the-last-persona-run.md

## Outcome

No code, test or release page cites a closed ticket, and each decision file is named by the question it answers.

## Why

Four source comments and one test case point to closed tickets, so five closed ticket files are still here. Six decision files keep dated names only because code and release pages cite them. Two test comments cite the old December 13 ruling, which is now `how-does-biomcp-treat-a-value-it-does-not-know.md`.

## Decisions

- Put the lasting reason in the comment itself, in one sentence, then delete the ticket file.
- Rename each dated decision to its question, and fix every link to it, in `sdlc/` too.
- `sdlc/pm.json` still names `planning/milestones.md`, which is gone. Remove the entry if nothing reads it.
- In `release/qualification.md`, the persona run applies only to a release that changes how people ask or what comes back, as its decision now says.
- No behavior changes.

## Proof

- `git grep` finds no link to a closed ticket or a dated decision name outside `sdlc/records/`.
- The landing gate passes.
