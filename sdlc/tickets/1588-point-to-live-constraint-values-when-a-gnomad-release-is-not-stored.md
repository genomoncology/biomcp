# 1588 — Point to live constraint values when a gnomAD release is not stored

Status: OPEN.

## Outcome

When a named gnomAD constraint release cannot be read because its table is not stored, the reply points an MCP client to the live constraint read as its next step, and says which release and transcript that read reports. A hosted user is never left without a route to constraint values.

## Why

In the 48-question run on 576182672 (`r48v1-arm-o-100-r3`, case `histone-h3-nomenclature`, MCP only), the agent asked for H3-3A, H3-3B, H3C2 and H3C3 constraint with `constraint_release: v4.1`. All four came back `unavailable`, reason `too-large`: the table is 95,546,041 bytes. `next` offered a `sync` of the table. The agent did not run it, never tried the read without a release, and left two choices blank.

On the same build the read without a release answers at once. H3-3B returns LOEUF 0.4807, and H3-3A returns the flag `no_exp_lof`. Both match the case's v4.1 key. The hosted store does not bake this table and hosted mode never suggests a sync, so a hosted user has no next step at all.

## Starts from

- `crates/biomcp-query/src/gene/next.rs`, `crates/biomcp-query/src/gene/sections/constraint.rs`, and tickets 1101, 1247 and 1258.

## Decisions

- PM decision 2026-12-19: add the live read without a release to `next`, in local and hosted mode. Say in the notice that it reports gnomAD's live v4 values and names its transcript.
- Never present live values as v4.1. Ticket 1258 records RAD51 LOEUF as 0.528 live and 0.467 in the v4.1 table. Find out why they differ (transcript or release) and say so in the report.
- The live read also returns observed and expected loss-of-function counts, which gnomAD's service already provides.

## Keeps

- Ticket 1101's default selection, ticket 1247's size limit and sync advice, and no sync suggestion in hosted mode.

## Proof

- Recorded cases for one gene and several genes with `v4.1` on an empty store, over the command line, compact MCP and hosted mode. Following `next` returns the values.

## Defers

- Baking the v4.1 table into the hosted image.
