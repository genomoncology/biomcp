# 1399 — docs-review-reply-gaps

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: 6a0a652acaa033ba9a796c08ca59b89af06cb1eb

Milestone: 10

## Outcome

Three replies the 2026-12-03 docs review found weaker than a user would expect, each settled one way and covered by a case:

1. `get gene 7q34` (a cytogenetic band where a gene ID is expected) returns `absent` with no route. It should say the input is a band and give the runnable `search gene --band 7q34` as `next`.
2. `variant assertions rs113488022 --source clinvar` exits 4 `failed` because ClinVar is `skipped` as `out-of-scope` for an rsID. Asking the one named source with an ID kind it can't take is a usage problem: exit 2 with a `next` that converts the rsID (or names the ID kinds ClinVar takes), not a source failure.
3. `variant population CA123643` returns `complete` with three `value.unknown` problems. Decide from the reply-status design records whether values that failed their check make the reply `partial`; if they do, fix it; if the design says `complete` is right, record why in the design and make the docs say so.
4. `biomcp discover` (an unknown command) exits 2 with `usage.unknown_command` and suggests the unrelated `help store`. An unknown command's suggestion should be a close command name or plain `help`, never an unrelated topic. Added 2026-12-03 from the fifth docs review.

## Why

Found as suspected core bugs while making the docs true (docs review 4 dispositions on branch ticket/0401-refresh-docs-site, `sdlc/records/2026-12-03-docs-review-4-dispositions.md`; reproduced on M5 in job j54064). Agent-first replies: an agent should not be left at a dead end or told a source failed when its own input was the problem.

## Proof

- Proof: each of the three commands as a case in CLI JSON and typed MCP, failing on main and passing after.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: gene get input checks, variant assertions source routing, reply status for unknown values (or the design note), and cases.
