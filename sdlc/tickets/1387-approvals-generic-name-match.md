# 1387 — approvals-generic-name-match

Status: COMPLETE.
Landed: 60e98e714032db81996512ecd71f7a430c4d6e24

Milestone: 10

## Outcome

Drugs@FDA approvals looked up by generic name find applications filed under a salt or ester form of that name: `copanlisib` finds Aliqopa `NDA209936`, whose active ingredient is `COPANLISIB DIHYDROCHLORIDE`. A name that matches only through a salt form says so in the reply. A name with no application at all still answers `absent`.

## Why

In the 1.0 confirmation round, GLM's regulatory-affairs case (ra-3) call 39 asked for Drugs@FDA approvals for `copanlisib` and BioMCP replied `absent`; call 41 then found NDA209936 another way. An agent trusting the first reply would wrongly report no approval. Evidence: the frozen-core confirmation record in BioMCP-Eval, `sdlc/records/2026-12-03-frozen-core-confirmation.md`, with the saved application `cases/round-1/cases/ra-3/sources/drugsfda-NDA209936.json`.

## Proof

- Proof: on main, the recorded copanlisib approvals lookup replies `absent`; after the fix it returns NDA209936, CLI JSON and typed MCP.
- Proof: a clean name (for example imatinib) is unchanged, and a name with no application stays `absent`.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: the Drugs@FDA name matching and its cases.
