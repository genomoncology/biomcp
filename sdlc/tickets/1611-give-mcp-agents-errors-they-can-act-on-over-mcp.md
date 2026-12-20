# 1611 — Give MCP agents errors they can act on over MCP

Status: COMPLETE.
Landed: b6d7c7eed8cf68f7818ecc822113f746f71e2f9d

## Outcome

An agent using MCP gets an error it can act on with the tools it has, in MCP form.

## Why

Found on 2026-12-19 rerunning 15 questions on main `043b82042` (records `fix19-arm-o-100-r3`, case `hla-cbz-oxc`).
- The agent called `drug` with `action: pgx_get`, source `cpic`, section `recommendations`, drug `oxcarbazepine`. The reply was `usage.retired`: "drug-text and guideline-text search are dropped; use search pgx --gene <SYMBOL> --source cpic". That is a command line call, and the reply has no `next`.
- The matching MCP call is `gene` with `action: pgx`. Its rows hold the CPIC level the question asked for (HLA-A and oxcarbazepine, level C). The agent never found it, read recommendation pages instead, and left that choice blank. Agents with the command line found it on the first call.

## Starts from

- `crates/biomcp-types/src/response/error/messages.rs`, `crates/biomcp/src/retired/`, the MCP argument builder, and how `next` already differs between the command line and MCP.

## Decisions

- PM decision 2026-12-19: fix the class. List every message an MCP call can return that names a command line call or flag. Where an equivalent MCP call exists, MCP replies give it, in `next` where the values are known. Generate the MCP form from one definition; do not keep a second hand-written list.
- A drug given with no gene in a CPIC call is understood as asking for that drug: say which genes CPIC pairs with it if one existing request answers that. Otherwise say a gene is needed and name the call.
- `drug` `pgx_get` and the CPIC card for a gene say where the pair level is.
- Command line messages stay as they are.

## Proof

- A test over all messages reachable from MCP fails when one names a command line call without an MCP form.
- Cases for the failing call above and its guideline twin, over MCP in full and compact modes and code mode.

## Defers

- Wording of help pages.
