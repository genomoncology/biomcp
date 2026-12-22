# 1648 — A long-running MCP server's memory levels off

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: memory levels off on the live service; back if it passes 50% or keeps rising for a day.

Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0 (release commit 038d01be1).
Files: scripts/hosted_label_memory.py, crates/biomcp-adapters/src/openfda_label/page.rs, crates/biomcp-query/src/drug/openfda_label/search_page.rs, docs/configuration.md

## Outcome

One MCP server process can answer calls all day without its memory growing each round.

## Evidence

Measured December 21, 2026: one server process reached 512 MB over three rounds of 40 calls. The second round added 53 MB and the third 19 MB, all on the metformin label call, and the memory wasn't handed back. A single command-line call peaks at 40 to 250 MB. That was too short to tell a leak from memory the process keeps for reuse.

## Expected

Memory levels off after the heaviest call has run a few times.

## Likely cause, to confirm

`get drug metformin label` reads eight openFDA pages, 54 MB in all. Either something keeps a page after the reply, or the allocator holds the freed space. Find out which before changing code, and correct the files above if the cause is elsewhere.

## Keeps

What label lookups return, and the call and reader limits.

## Proof

- A long run on Linux repeats the 40 calls at least 20 times on one process and records memory after each round. It goes in the existing label memory script.
- If memory is held by our code, a replay test shows it growing today and level after the fix.
- If it levels off, `docs/configuration.md` states the level to plan for, and this closes with the numbers.
