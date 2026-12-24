# Plan: BioMCP after 1.0

BioMCP 1.0.1 was published on December 23, 2026, two days after 1.0.0, and the hosted service and website at [biomcp.org](https://biomcp.org) run it. Relay holds each ticket's status.

## Promises

- BioMCP gives source records and [makes no clinical decisions](decisions/who-is-biomcp-for-and-what-does-it-do.md). A complete answer to the wrong question is a bug (Ian, December 8, 2026).
- [The same question gets the same answer](decisions/what-makes-a-biomcp-answer-right.md), and any wrong fact counts against us.
- No notice says more than its source does, and a source's failure is never shown as "nothing found".
- [Ian approves](decisions/who-approves-a-release.md) every tag, publication and deploy, and no package version is used twice.
- No check, limit or allow list is loosened to pass.

## Done

- [BioMCP 1.0.1](initiatives/1-0-1.md), December 23, 2026: it fixed what the first day of 1.0 found.
- The simpler website, with one page for connecting an app, went live with it. The hosting repository deploys the site; this one owns its pages, titles, redirects and checks.

## Milestone 1.0.2: small fixes to misleading replies

Landed: search tables show what the search matched (1661), a rejected key from the environment names its variable (1662), a trait search for a common word lists every matching trait (1663), what was asked helps choose the record (1665), a brand's numbers say whose they are (1666), the star count in the site's header keeps itself current (1667), the nightly check knows that a disease name now opens (1668), a broader name is not offered as the disease's own (1669), and a server renews its GTR copy without running out of memory (1664). In work: main is ready for the release (1670).

A question that 1.0.1 answers is still answered; only a wrong choice or a refusal changes. A bug joins only if someone would be misled or stopped by it, and the ticket says who reported it.

**Done when:** 1670 has landed, GenCC's own renewal has run once from the live source, the [release checks](decisions/what-does-the-release-run-check.md) pass, and Ian says it ships.

## Milestone: later

Nothing here starts until Ian picks it. On December 24, 2026 Ian said to finish 1.0.2 and then stop for now. 1.0.2 takes no new problems, except a failed release check or something in 1.0.2 itself that would mislead people.

- [One answer to which drug a name means](initiatives/drug-names.md): try a local table of drug names before rewriting the live lookups.
- [1.1](decisions/what-comes-in-1-1.md): datasets, documents, and saved work for hosted accounts. The [saved work design](planning/saved-work.md) covers both that and the part that shipped in 1.0.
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
