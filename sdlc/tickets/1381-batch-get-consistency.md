# 1381 — batch-get-consistency

Status: COMPLETE.
Landed: 388cbae1346a5bddd59e3e9f9f8ea788f634d914

Milestone: 10

## Outcome

- A get of several IDs that finds some and not others names the missing ones in `absent` and is not `partial` for that reason alone, for every record type, as ticket 1073's decision requires. 1365 made genes do this; drugs, variants, diseases, trials and the rest still say `partial`.
- On the CLI, `get drug Xeljanz Olumiant label` and `get drug Xeljanz,Olumiant label` either work as a batch or are refused with one runnable call per drug, as typed MCP does since 1368. A refusal must never offer a search for the whole comma string.
- `saved show` with no name reads its notes, searches and lists in one read transaction, as export does since 1370.

## Why

Reviews of 1365, 1368 and 1370 found these three inconsistencies left after their fixes. None is a wrong answer, but each gives agents and people a different reply for the same situation.

## Proof

- Proof: outside-in CLI and typed-MCP cases for a mixed found/absent batch on at least drug, variant and trial; the two CLI drug forms; and a concurrent `saved show` witness.
- Proof: `make handoff-check` on the exact handoff revision.

## Starts from

- Starts from: the shared status and absent handling 1365 touched, the CLI drug get argument handling, and the saved show reader.

## Keeps

- Keeps: 1073's batch and section rules; the catalog ceiling.

## Defers

- Defers: nothing.

## Changes

- Changes: status handling for batch gets, CLI drug get arguments, saved show, and cases.
