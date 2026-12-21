# 1432 — docs-after-name-rules

Status: COMPLETE.
Landed: 58fa5e3eb2b6d8eeb397c9c19b0fc322baef54ad

Milestone: 10

## Outcome

Main holds the finished docs site and every public document matches what the 1.0 code does. The ticket branch merges `origin/ticket/0401-refresh-docs-site` (which carries 0401, 1400, 1406, 1419 and 1425, all accepted) into current main, resolves the 17 two-sided files, regenerates every generated page, and fixes each BLOCKS and SHOULD FIX item of the [2026-12-09 docs review](../records/2026-12-09-docs-review-release-candidate.md) that names a file in this repository: B1 to B5, S1, the docs half of S2, S3, S4, S7 and S8. Nothing is published by landing this: the hosted service serves the docs commit its own pin names.

## Why

Ian, 2026-12-08: "We want the website to be fully done. Make sure we do a full review of the documentation: that it's ready to go and that it covers all the features." Ian, 2026-12-09: "the full documentation, making sure the documentation is complete and understandable, searchable. Clean." The docs branch changes 30 product files main lacks (help text, `saved` in the root command list), so a release tagged from main without it would print help the published reference does not describe.

PM decision, 2026-12-09: the docs line lands on main now through this ticket, before the tag, and later tickets that change a reply update its pages in the same change. Ian's hold of 2026-11-11 is on publishing 1.0; private main publishes nothing. This replaces 0401's "main takes the site after publication". 0401, 1400, 1406, 1419 and 1425 close as landed through this ticket.

PM decision, 2026-12-09: the proof is the punch list, not a grade (Ian, 2026-12-03: "make a one-time punch list and fix them and then be done"). The earlier "graded A or better" line is withdrawn. The BioData page retitle is already done on the docs branch.

## Covers

- The merge: keep the docs branch's side where the review says it is the correct one (for example the batch-get status sentence in `release/notes.md`), and main's side for code.
- Generated pages after the merge: command reference, settings (`sync_timeout_seconds` 600, `drug_name_lookup_seconds`), the dbSNP source page, the source count.
- The eleven hand-written statements the name rules changed (review section 3, third table), including the gene name rule, `get protein` input forms, the FDA label choice rule and the search status rule in `envelope.yaml`.
- Repo docs outside the site: `release/notes.md` (label rule, 600-second default, `complete` for a mixed batch get, entries for dbSNP and merged rsIDs, legacy variant names, the gene name rule, the single drug resolver, combination products), `docs/cautions.md`, `docs/configuration.md`, `docs/upgrade.md`, `docs/recipes.md`.
- `ROADMAP.md`: no `sdlc/tickets/` link, no "clinical review" claim (BioMCP makes no clinical decisions and no page promises clinical review), no open box for finished work.
- Internal wording in the seven public places the review lists, including two source-terms strings in the adapters.
- One page says which sources the hosted service leaves out and why, in words that match the hosted terms page; the MCP page links the hosted privacy and terms pages.
- The sidebar lists saved work, the glossary and the client pages; `grant` has an entity guide; "hosted" means the hosted service everywhere, and a server someone runs with `--hosted` is called that.
- Site examples are re-recorded on the merged head, and the prose beside each changed example is re-read.

## Keeps

- Keeps: no draft or placeholder language anywhere public; no private project, internal repository, path, job ID or machine name in a public file; the LICENSE holder, release dates and support address stay as they are until Ian answers (review S5), and the ticket changes none of them.

## Proof

- Proof: `make site-build docs-check` and the landing gate on the merged head; `git merge-base --is-ancestor origin/ticket/0401-refresh-docs-site HEAD` holds; the review's greps find nothing ("without alias expansion", "(default 120)", "most indications", "JavaScript shell", "clinical review" in `ROADMAP.md`, draft, TODO, placeholder, "coming soon"), each remaining hit justified in the handoff; every `site/examples/*/ran` file carries a date on or after the merge.

## Starts from

- Starts from: `origin/ticket/0401-refresh-docs-site`, the 2026-12-09 docs review record, `sdlc/features.md`, the 1425 developer's page list in `sdlc/tickets/1425-docs-launch-fixes.md`, and tickets 1416, 1417, 1420 to 1422 and 1426 to 1431.