# Plan: BioMCP after 1.0

BioMCP 1.0.0 was published on December 21, 2026, and the hosted service and website at [biomcp.org](https://biomcp.org) run it. Relay holds each ticket's status.

## Promises

- BioMCP gives source records and [makes no clinical decisions](decisions/who-is-biomcp-for-and-what-does-it-do.md). A complete answer to the wrong question is a bug (Ian, December 8, 2026).
- [The same question gets the same answer](decisions/what-makes-a-biomcp-answer-right.md), and any wrong fact counts against us.
- No notice says more than its source does, and a source's failure is never shown as "nothing found".
- [Ian approves](decisions/who-approves-a-release.md) every tag, publication and deploy, and no package version is used twice.
- No check, limit or allow list is loosened to pass.

## Milestone 1.0.1: fix what the first day found

[BioMCP 1.0.1](initiatives/1-0-1.md) fixes replies that mislead, output that is hard to read in a terminal, and trouble on a first install or a shared computer. Its page has the order. Every bug marked `Milestone: 1.0.1` belongs to it.

**Done when:** its page's list is true, the [release checks](decisions/what-does-the-release-run-check.md) pass, and Ian says it ships.

## Milestone: a simpler website

A smaller site with one page for connecting an app, titles that follow real searches, and a hosted account page people can finish by themselves. The initiative and its order live in the hosting repository, which deploys it. This repository owns the pages, titles, redirect data and site checks: tickets 1626 and 1627 are left, and 1644 is a small fix beside them. No BioMCP release is needed.

**Done when:** about 248 pages remain, every old address still leads somewhere, and the new site is live.

## Milestone: later

Nothing here starts until 1.0.1 is out and Ian picks it.

- [One answer to which drug a name means](initiatives/drug-names.md): try a local table of drug names before rewriting the live lookups.
- [1.1](decisions/what-comes-in-1-1.md): datasets, documents and saved work that lasts. The [saved work design](planning/saved-work.md) is built and on main.
- Gene-set enrichment (1028) waits for a ruling.
- [Sources to add](planning/sources-to-add.md) and [ideas](ideas/) hold the rest.

## How work lands

- One builder and one fresh reviewer for each ticket. The fault is shown failing first, then passing. `relay ticket land` runs the full landing gate, and nothing lands on a narrower check.
- [What a change must prove](decisions/what-must-a-change-prove-before-it-lands.md) covers tests, live reads and release notes. A change to a reply also updates its docs pages and saved replies.
- Find the cause from the question, the command and the reply before filing a fix. Rewrite a question that asks for something its source doesn't hold.
- The long stress suite runs once, before a release.

## Where time goes

- The dearest ticket before 1.0 was the drug-name redesign, at 50 million tokens. Six landed tickets that day averaged 20 million.
- Most waste was queued jobs that failed late on structure, lint or stale generated files. Run the quick checks in every fix loop, and `make handoff-check` once before handing over.
- Not cut: a live read for a fix to a live source, a fresh review of risky code, and the full check before landing.

## Waiting on Ian

- Whether gene-set enrichment (1028) lands or is dropped.
- Whether to add `https://biomcp.org/mcp` to the MCP registry entry.
