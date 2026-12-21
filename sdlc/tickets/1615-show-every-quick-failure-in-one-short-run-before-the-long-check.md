# 1615 — Show every quick failure in one short run before the long check

Status: COMPLETE.
Landed: 2965571afe58ff68140bf4b9bcaa6b0139166876

## Outcome

A developer runs one command after a change and sees every quick failure together in about two minutes: structure, lint, stale generated pages, stale schemas, first-read examples and text rules. The queued check then only confirms.

## Why

- On 2026-12-19 and 20, 83 of 105 BioMCP developer jobs on one build machine did not pass, mostly for one of these (Jarvis, question 15738). Ticket 1611's landing ran 20 minutes and failed at the first-read check. Gate 2913 ran 45 minutes and failed on stale reference pages.
- `make handoff-check` already runs the text rules, format, structure and lint in 51 seconds. It leaves out generated pages, schemas, first-read examples and the hosted-instructions size, and stops at the secret scan when the copy has no Git history.
- In the landing check, pages and schemas are compared near the end.

## Decisions

- PM, 2026-12-20: extend `handoff-check`; do not add a second command. It first regenerates the reference pages and schemas, writes them into the tree and lists what changed, then runs every quick check and reports all failures together.
- Say plainly when the secret scan cannot run for lack of history; the landing check still runs it.
- The landing check compares generated pages and schemas and runs the first-read check before any long stage. It never regenerates.
- No limit is weakened.

## Proof

- With one long function, one unchecked index, one missing assert message, one stale page, one stale schema and one broken example planted together, one run names all six.
- The same six fail the landing check before the cases start.
- Time before and after on the build machine.
