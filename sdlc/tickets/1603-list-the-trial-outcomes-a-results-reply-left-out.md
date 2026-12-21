# 1603 — List the trial outcomes a results reply left out

Status: COMPLETE.
Landed: 0d7c1ec8f02476442d4749b4dddffe0d4d97b91a

## Outcome

A trial results reply that cannot show everything lists the outcome titles it left out and how to search them.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get trial NCT02623699 results` returns 8 of 245 records. Its first next step is another page, and nothing says which outcomes remain. In case `sod1-valor-surrogate` one agent got two early safety tables and another searched a saved reply for a primary p-value that was not in it. Searching with `find` works: "neurofilament" returned under 6 KB.

## Starts from

- The trial `results` section and its next steps.

## Decisions

- PM decision 2026-12-19: list the remaining outcome titles with type (primary, secondary) and time frame, primary first, capped, with the count left over. Put the `find` step before the page step.
- Primary outcomes come before secondary ones in the records shown.
- Stay within today's reply size limits.

## Proof

- Cases for a trial with many outcomes, one that fits whole, a `find` match and a `find` with no match, over the command line and MCP.

## Defers

- Nothing.
