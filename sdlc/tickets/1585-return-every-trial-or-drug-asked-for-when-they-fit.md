# 1585 — Return every trial or drug asked for when they fit

Status: COMPLETE.
Landed: 1581cff808c51977ff868982298b5c1b4bcc3a87

## Outcome

Asking for several trials or drugs in one command line call returns all of them when they fit in what a shell agent can read, so the agent does not fetch them one by one.

## Why

On aa6b60a6f, and the same on 10cdc3347, `get trial NCT03548987,NCT04184622,NCT04657003,NCT04657016,NCT05822830 flow` returns 1 of 5 trials in 6,222 bytes, and `arms outcomes` returns 1 of 5 in 9,011 bytes. Both say `complete` with a `page` step for the rest. In the practice questions of 2026-12-18 one agent then made 29 single-trial calls, and a ten-drug approvals call came back with 7. The limit is `trial_batch_bytes` and `drug_batch_bytes`, default 16 KiB, set for an MCP client that cut replies near 20 KB. Shell agents read about 50 KB before a cut.

## Starts from

- `crates/biomcp-query/src/context.rs`, the batch byte limits in the configuration defaults, and tickets 1535 and 1539.

## Decisions

- PM decision 2026-12-18: keep 16 KiB for MCP. On the command line default both limits to 40 KiB. An explicit setting wins for both.
- When the next record does not fit, still return later ones that do, in the order asked, and name the ones left out in `next` with one command. Do not return fewer than the limit allows because one record is large.
- Say in the reply how many of the records asked for came back, where an agent will see it first.
- Do not drop a trial's enrollment, sponsor or dates from a batch when a single `get` with the same sections shows them.

## Keeps

- MCP reply sizes, single `get` replies, and the `page` step's meaning.

## Proof

- Cases for five trials with `flow`, five with `arms outcomes`, ten drugs with `approvals`, one very large record among small ones, and the same calls over MCP at 16 KiB.

## Defers

- MCP limits on Claude and ChatGPT, which need a real client measurement.
