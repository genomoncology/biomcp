# Plan: BioMCP after 1.0

**In work: 1.0.3**, since December 26, 2026. BioMCP 1.0.2 is published, and [biomcp.org](https://biomcp.org) runs it. A user reported two faults in public issue 299, both confirmed, and Ian asked for their fixes. After 1.0.3 the project pauses again, as it did on December 24.

**What wakes it from a pause:** a person reports something (a GitHub issue, an email, or Ian), the site is down or its data stops renewing, or there is a security problem. What we find ourselves becomes one line in [ideas.md](ideas.md), not a ticket and not a fix.

## Milestone: 1.0.3

- Main names 1.0.3, before anything else lands, so that the landing gate compares replies with the published 1.0.2.
- A disease search lists only the chosen ontology's own terms, and no suggested command is refused.
- A drug search that finds nothing answers in its normal time, however many names the drug has.
- A hosted call returns the answers it has when its time runs out.
- A site count counts the trials that the search lists.
- CPIC pages by brand name, and genes CPIC lists under an older symbol, reach every row.
- A gene's other name opens that gene, and never a different one.

All seven landed on December 26, 2026 (1671 to 1677). Ian asked for the last four when the report's causes turned up related faults.

**Done when** main is ready (1678), the release checks have passed on that commit, and Ian has been asked for his yes to publish.

## Promises

- BioMCP gives source records and [makes no clinical decisions](decisions/who-is-biomcp-for-and-what-does-it-do.md). A complete answer to the wrong question is a bug (Ian, December 8, 2026).
- [The same question gets the same answer](decisions/what-makes-a-biomcp-answer-right.md), and any wrong fact counts against us.
- No notice says more than its source does, and a source's failure is never shown as "nothing found".
- [Ian approves](decisions/who-approves-a-release.md) every tag, publication and deploy, and no package version is used twice.
- No check, limit or allow list is loosened to pass.

## Done

- [BioMCP 1.0.1](initiatives/1-0-1.md), December 23, 2026: it fixed what the first day of 1.0 found.
- BioMCP 1.0.2, December 24, 2026: small fixes to misleading replies. A drug's boxed warning opens a label that has one, a disease opens by its name, a brand's numbers say whose they are, and a server renews its own saved copies without running out of memory (1661 to 1670; `CHANGELOG.md` has the list).
- The simpler website, with one page for connecting an app, went live with 1.0.1. The hosting repository deploys the site; this one owns its pages, titles, redirects and checks.

## Milestone: later

Nothing here starts until Ian picks it.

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
