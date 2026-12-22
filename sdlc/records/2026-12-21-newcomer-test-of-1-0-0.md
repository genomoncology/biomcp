# Newcomer test of the released 1.0.0, December 21, 2026

An agent played a first-time user. It knew only the public website and the released program, installed by the site's own steps into a clean home folder on Linux x86_64. Ian ordered the test, and this is its report as written. The website has been rebuilt since, so read its website findings as history.

**BioMCP 1.0.0** (commit e543b6b, linux x86_64). I installed it into a fresh folder with a clean environment. I never rendered a page, so every website visual grade comes from text and HTML only.

## Tasks

1. **BRAF V600E.**
   - **Attempts:** four.
   - **Outcome:** it works, but you have to find the path yourself.
   - **What I did:** `search variant "BRAF V600E"` silently took the text as gene plus protein. The first hit was an odd `delinsTT` record, and the real variant `chr7:g.140753336A>T` was second. `get variant 'BRAF V600E' civic` gave 227 evidence items and 13 assertions, with PubMed IDs and civicdb links.
   - **Drugs:** `search drug --target BRAF` failed (see concern 3). The route the error pointed to, `get protein BRAF chembl`, listed 14 drugs. Dabrafenib, vemurafenib and encorafenib are phase 4, and regorafenib and sorafenib are only general RAF inhibitors. CIViC gave the V600E-specific pairings: dabrafenib with trametinib, and vemurafenib with cobimetinib.

2. **Recruiting EGFR-mutant NSCLC trials.**
   - **Attempts:** three. I guessed `--mutation` first, and it said "retired; use: --variant".
   - **Outcome:** `--variant "EGFR L858R"` returned 42 trials, each with an NCT ID and a ClinicalTrials.gov link. `--variant EGFR` returned 631, including a lung cancer registry and an unrelated immunotherapy study. The tool warns that it does a text match on eligibility criteria, which is honest but loose.

3. **Articles on KRAS.**
   - **Attempts:** two.
   - **Outcome:** `--since 2026-11-01 --sort date` gave 584 hits, and `get article 43219786` gave the abstract, DOI and authors in 0.5s. The JSON search items have no top-level `title` or `journal`, so my first extraction came back empty.
   - **Relevance:** a *H. pylori* obesity paper ranked first, and I didn't confirm it mentions KRAS.

4. **Boxed warning.**
   - **Attempts:** three.
   - **Outcome:** `get drug warfarin label` shows no text by default. Only a hint line says to pass `--label-section`. `--label-section boxed_warning` returned the bleeding-risk box.
   - **Problem:** it picked one of 78 labels, an ANDA generic, over Coumadin, and marked the reply "partial". Vemurafenib correctly returned "no data" for the box, but never says plainly that no box exists.

5. **Quickstart.**
   - **Attempts:** one.
   - **Outcome:** every command matched the page, including exit codes 2 and 1. The homepage trial one-liner returned different NCT IDs from the page, which is live drift. `help examples` and `help questions` are good.

6. **Five fresh HOMEs, `get gene TP53` as the first command.**
   - **Outcome:** five of five succeeded, at 5.17, 5.25, 5.03, 5.20 and 5.29 seconds. Stderr was empty. A second run took 0.02s.
   - **Problem:** five seconds of silence on first use, with no progress message.

## Concerns, most serious first

1. **Install (minor).** The script worked in about 4.6s with a checksum, but never says to put `~/.local/bin` on PATH. The site covers this only after the fact, in "If the command is not found".
2. **Tool: default output is JSON, and `--help` is JSON too.** `biomcp --help` printed about 250 lines of JSON, including a dense one-line capability dump. A newcomer expecting usage text gets a `biomcp.help/7` document. Quickstart step 1 uses `--format md`, but the install, homepage and most examples assume `jq`.
3. **Tool: the error message contradicts its own code.** `biomcp search drug --target BRAF` gave `usage.retired` with the message "drug search filter --target is not yet supported". "Retired" and "not yet supported" mean opposite things. The obvious "which drugs hit BRAF" has no direct command.
4. **Tool: Markdown output is badly broken.**
   - `get variant ... --format md` shows `chr7:g.140753336A&gt;T`.
   - The abstract shows `KRAS&lt;sup&gt;G12C&lt;/sup&gt;`.
   - The trial table repeats the columns "Items", "Total", "Date" and "Kind", and puts raw JSON arrays in cells.
   - The article table has "Pmid" three times.
   - `get variant 'BRAF V600E' civic --format md` shows an empty "Identity" heading, and its top-level `get` is routed as unresolved.
5. **Tool: the usage error is jargon.** `biomcp get gene` prints "required option missing: add error.option with a value valid_values accepts". A person can't parse that, though the exit code is correct.
6. **Tool: cryptic warnings.** The BRAF variant search returned `problems: value.unknown` twice with no explanation.
7. **Tool: `biomcp health` took 15.9s** with no progress output.
8. **Website.**
   - There is no privacy page (`/privacy/` and `/safety/` both return 404), although the warning about identifying data is on the homepage and the quickstart.
   - I don't see a newcomer path for the typical question "which drugs for this variant". It requires ChEMBL via the protein, or CIViC.
   - The `/index.md` trick works, but `/getting-started/installation/index.md` returns a 404 HTML page (only `.md` works).
9. **Trust (positive).** Replies list sources with a state. Trial and label results carry URLs and dates. Licences are named. The tool disclaims clinical decisions. I found no secret leakage, and no key was needed.

## Grades

| Item | Grade | Evidence |
|---|---|---|
| First impression | B | Clear tagline and a real example; the "Ian Maurer writes the blog" line is odd. |
| Clarity of what it is | A- | "command line tool and MCP server" is stated up front. |
| Who it's for | B | The homepage names clinicians, researchers and agent builders, but the tool is plainly built for agents and jq users. |
| Homepage layout (text only) | B | The structure is sensible: connect, example, capability table, install. |
| Visual consistency (text only) | B | Starlight theme, dark and light. Not rendered, so unverifiable. |
| Navigation (text only) | B | The links work. There is no privacy page. |
| Install instructions | A- | One line, with checksum and alternatives. |
| Install success | A | Worked first try. |
| Quickstart | A | Matched the page exactly. |
| CLI help | C | It is complete but unreadable JSON. |
| Command discoverability | C+ | `help examples` is good; `--target` is missing, and I found `--label-section` only through a hint. |
| Error messages | C- | Self-contradictory or jargon, but the `next` suggestions help. |
| Output readability | D | JSON is dense, and Markdown has escapes and duplicated columns. |
| Output usefulness | B+ | Rich and accurate (CIViC, ChEMBL, label text). |
| Source attribution and trust | A | Source state, URLs and licences on every reply. |
| Speed | B | 0.02 to 0.5s warm; 5s cold with no message; health 16s. |
| Docs depth | A- | 592 pages, per-command reference, `llms.txt`. |
| Examples | A- | Worked, with output; some drift. |
| Privacy/safety guidance | B | Clear warning on the homepage and in the quickstart, but no dedicated page. |
| Overall | B | Excellent substance, rough human ergonomics. |

## Five changes for a newcomer's first hour

1. Make `--help` readable plain text and have `--format md` be the default on a terminal.
2. Fix Markdown rendering: HTML escapes, duplicated column names, and tables full of JSON cells.
3. Add an "which drugs target this gene or variant" command, or document it on the BRAF/drug page, and fix the contradictory `usage.retired` wording.
4. Print a one-line "first run, building index (about 5s)" message, and show progress for `health`.
5. Rewrite errors in plain English, make label sections visible by default (list the section names in the output, and state clearly when a boxed warning does not exist), and add a privacy page.
