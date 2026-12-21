# 1258 — connector-constraint-release-unreachable

Status: COMPLETE.
Landed: 4e71470844f630255339c028667a976c5670bb97

Milestone: 10

## Outcome

An MCP client with no shell can read gnomAD constraint for a named release (`constraint_release: v4.1` or `v4.0`) on a store that does not yet hold that release's table. Either the read loads the table itself, or its reply's `next` names a call the client can make over MCP that loads it, after which the same read answers. Nothing leads the client to answer from another release without saying so.

## Why

Found in a recorded evaluation on 2026-11-22 (batch `six-o-compact-a`, round 1 task cb-3, MCP tools only, no shell). The task asks for LOEUF from gnomAD's v4.1 constraint file. The agent's v4.1 read returned `syncing`. It read `help sync` and called a `sync` tool with `{"bundle": "gnomad-constraint-v4.1"}`, which the server refused with JSON-RPC `Invalid params`, since no typed `sync` tool exists. A v4.0 read also returned `syncing`. It then read constraint with no release, which answered `complete` with `"version": "v4"` values, not v4.1 (RAD51 LOEUF 0.528), and the agent answered from those. The task's key gives the v4.1 values (RAD51 0.467). The graders marked wrong the ten items that rest on the LOEUF values, cb-3 items 3 to 6 and 8 to 13.

Ticket 1101 (release and MANE transcript choice) had landed in that build; it is not the cause. Ticket 1247 covers the command line's `syncing` state and its `next` for a first read over the size limit. This ticket is the MCP route, where the command line's sync advice cannot be followed by name.

## Evidence

Built binary 1.0.0 at 0e329b6d1b59, `serve --tool-mode typed`, fresh store:

- `tools/list` offers no `sync` tool. `tools/call` `sync` with `{"bundle":"gnomad-constraint-v4.1"}` returns error -32602 `Invalid params`.
- `gene` `{"action":"get","get":{"id":"RAD51","section":"constraint","constraint_release":"v4.1"}}` returns `status: partial`, gnomAD `reason: syncing`, and a `next` that offers an OncoKB key help call and other gene sections, with no route to the table.
- `biomcp` `{"args":["sync","gnomad-constraint-v4.1"]}` works: `status: complete`, 211,523 rows, 95,546,041 bytes. So the route exists but nothing in the reply points to it.

## Proof

- Proof: outside-in MCP cases on a fresh store with the v4.1 table recorded: the v4.1 constraint read either answers with v4.1 values, or replies with a state that is not `syncing` and a `next` that is an MCP call which loads the table; following that `next` and repeating the read returns the v4.1 MANE Select values. A named-release read never answers from another release.

## Starts from

- Starts from: ticket 1247's first-read reply, the typed MCP catalog's `next` mapping, and `crates/biomcp-query/src/gene/sections/constraint.rs`.

## Keeps

- Keeps: the unqualified constraint read's default selection (ticket 1101); hosted mode never suggests an explicit sync; no new typed tool unless the `next` route through the existing tools cannot be made to work.

## Defers

- Defers: other bundles over MCP; file each when a case shows it.
