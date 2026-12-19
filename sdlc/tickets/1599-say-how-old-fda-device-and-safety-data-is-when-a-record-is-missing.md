# 1599 — Say how old FDA device and safety data is when a record is missing

Status: OPEN.

## Outcome

When FDA device or safety data is older than the decision asked about, the reply says how old it is. A request over a size limit gets the corrected command.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get diagnostic P240010 regulatory --supplement S006 --source fda-pma` says "FDA PMA has no supplement S006 for P240010". A reviewer found S006 on FDA's own page, decided 2026-12-11; openFDA's copy is dated 2026-12-07. Every setup failed case `alk-nsclc-line` on this supplement. Ticket 1581 fixed searches, not this path.
- FDA safety signal rows omit the "as of" date that FDA prints in the status column's heading. Case `fda-aems-eu-signals` needed it.
- `--limit 100` is refused (the maximum is 50) and `next` offers only help. Agents in two cases hit this three times.

## Starts from

- `crates/biomcp-query/src/diagnostic/pma.rs`, `crates/biomcp-adapters/src/fda_signals/table.rs`, and tickets 1576, 1577 and 1581.

## Decisions

- PM decision 2026-12-19: a missing PMA or supplement reads "not in openFDA's copy dated X; a later decision may not be there yet", with the link to that record on FDA's site. Never say FDA has no such supplement.
- Show the signal status date as FDA states it.
- When a limit is over the maximum, `next` gives the same command with the maximum.

## Proof

- Cases for a missing supplement, a missing PMA, a present one, a signal row with a status date, and an over-limit request over the command line and MCP.

## Defers

- Reading FDA's PMA pages directly. Sharing one read between simultaneous safety signal calls (ticket 1537, set for 1.0.1).
