# 1518 — BioMCP builds on the BioData 1.0 candidate

Status: COMPLETE.
Landed: 2c3735f32f8e3e0e3f5644d0e7deed28d55128be

## Outcome

BioMCP builds on the BioData 1.0 candidate: manifest, lockfile and `deny.toml` pin its exact commit, every adapter builds without empty defaults added just to compile, and replaying the saved replies through conversion, the CLI and MCP shows no change except a listed, intended correction.

## Why

The BioData 1.0 cross-project review (2026-12-13, release condition): changing only the BioData pin left 29 missing-field initializers in 20 adapter files; unchanged served schemas do not prove a drop-in upgrade. Ian, 2026-12-13: BioMCP updates to BioData after the projects that rely on it approve the candidate.

## Decisions

- PM decision 2026-12-13: start once BioData 0061-0066 have landed; the PM sends the candidate to each dependent project for approval in parallel with this ticket, and any later BioData content change restarts both.
- Fill each new field from the publisher's data or leave it absent with a reason; never an empty default only to pass compilation.
- Re-cut the schema baseline after the last shape change; list major bumps in the release notes.

## Proof

The full saved-reply replay with its intended-change list; the hosted and offline builds; served schema copies equal BioData's; `make schema-release-exact`; the fast check.

## Depends on

BioData 0066.
