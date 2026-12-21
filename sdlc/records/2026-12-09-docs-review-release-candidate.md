# BioMCP docs system review before 1.0 (2026-12-09)

Reviewer: fresh, read-only. Nothing was built, run or changed.

## 1. Grade

**C, 70% (21 of 30). Provisional.** No cap applied (no dimension is 0, and no install or quickstart step was shown false).

The grade is for the docs branch as it stands today, judged against the code on main that 1.0 will ship. Almost all of the lost points come from one cause: the docs branch has not merged the 29 commits main gained on 2026-12-08/09, so several pages and about a dozen reference pages describe behaviour main no longer has. Once the merge, the page fixes below and the re-recording are done, the same rubric gives about 26 of 30 (87%, a B). An A (27 of 30 with nothing below 2) is not realistically reachable before release; see finding S6.

Provisional for three reasons: I could not build the site, I could not install 1.0 (no package is published), and I read 31 pages in full plus about 20 in part, which is below the skill's 20% sample of the 583-page site. Mechanical checks (links, anchors, titles, descriptions, command and option lists, source lists, settings) covered all 583 pages.

### Snapshot

- Docs branch: the docs branch checkout, `8fc8c49c8` (2026-12-08 14:26), clean tree.
- Code: the core repository, `cc7514d4c`.
- Merge base: `00aa682e1` ("File the launch docs review and 1425", 2026-12-08 10:02). Main has 29 commits the docs branch lacks; the docs branch has 291 commits main lacks.
- Hosting repo: `biomcp-hosting` at `a06a197`.
- Site: Astro 7 + Starlight 0.42.6, 583 committed pages (255 command pages, 156 schema pages, 68 source pages, 16 answers, about 88 hand-written). BioData pages, `llms.txt`, `llms-full.txt`, `llms-reference.txt`, the sitemap, `robots.txt` and the Markdown twins exist only after a build.
- Pages read in full: `README.md`, site `index.mdx`, `getting-started/use-the-mcp`, `installation`, `first-query`, `mcp-clients`, `api-keys`, `api-keys/config-file`, `remote-http`, `mcp-clients/chatgpt`, `claude-desktop`, `claude-code`, `codex`, `check-connection`, `agent-skill`, `what-the-tool-can-change`, `sources/index`, `reference/data-sources`, `troubleshooting`, `troubleshooting/usage-errors`, `results`, `drugs-and-safety`, `drugs-and-safety/labels`, `genes-and-proteins`, `how-to/annotate-variants`, `find-trials`, `companion-diagnostics`, `pgx-guidelines`, `saved-work`, `local-data`, `changes`. Read in part: `concepts/progressive-disclosure`, `reference/envelope`, `reference/mcp-server`, `reference/entities`, `reference/settings`, eight `user-guide` pages, `sources/faers`, `docs/cautions.md`, `docs/configuration.md`, `release/notes.md`, `ROADMAP.md`, and all hosted pages (`home`, `support`, `tools`, `privacy`, `terms`, `account`).

### Dimension table

| Dimension | Score | Evidence |
| --- | --- | --- |
| First success | 2 | `README.md:1-36` gives what it is, one install line and `biomcp get gene KRAS` with its reply. The quickstart (`first-query.mdx`) is five written steps with recorded output. Held at 2 because the install could not be walked (nothing published) and the README assumes `uv` is already installed. |
| Truth | 1 | Entry pages match main. But several deeper pages and about a dozen reference pages show behaviour main changed: gene options "exact" (three reference pages, two how-to pages), sync default 120 (now 600), the label choice rule, `get protein` input, source count 68 (now 69), and "can still be complete" for an unfinished name lookup. Details in section 3. |
| Examples | 2 | 231 recorded examples with `run.sh`, output and run date; the build compares the 21 `exact` ones byte for byte. Live ones are not re-run by the gate, and all were recorded before main's name-rule commits (154 on 2026-12-03, 64 on 2026-12-08, 11 on 2026-10-27, 2 on 2026-12-04). |
| One goal per page | 2 | Every page declares a `kind` and most keep to it. Lapses: `remote-http.mdx:61-65` carries a section for operators of a multi-task hosted deployment; `reference/mcp-server.md:92-126` is long explanation inside a reference page; `api-keys.mdx:24-26` opens a how-to with "Key tiers", an operator concept. |
| Findability | 3 | Task-named sidebar (`site/product.config.mjs:72-88`), Starlight's built-in Pagefind search, 5,715 internal links and anchors resolve by reading, no page lacks an incoming link, and JSON help carries `docs_url`. Weak spot: 21 hand-written pages are not in the sidebar (S7). |
| Reference completeness | 2 | Command, schema, source and settings pages are generated from the program and checked. All 247 command sections and 692 options match main by name. Gaps against main: no dbSNP source page, no `drug_name_lookup_seconds` setting, stale text on about a dozen command pages, and no entity guide for `grant`. |
| Surface parity | 2 | CLI is covered throughout; MCP typed mode has a reference page and a table that matches main. Hand-written guides show CLI commands only, and no page says which sources the hosted service leaves out (S1). |
| Clarity | 2 | Hand-written pages are plain and short. Lapses: process language shown to readers (`use-the-mcp.mdx:34`, `chatgpt.mdx:30`), internal review notes in the public source table (`reference/data-sources.md:16,19`), "hosted" used for two different things, dense generated option cells. |
| Agent readiness | 3 | `scripts/agent-files.mjs` writes `llms.txt` (H1, blockquote, spine, sections, Optional), `llms-full.txt` (guides, capped at 1,000,000 bytes), `llms-reference.txt`, and a `.md` twin per page; `Footer.astro` adds View Markdown and Copy Markdown. Not proven without a build. |
| Upkeep | 2 | On the docs branch the landing gate builds the site (`scripts/landing_gate.py:27`) with strict checks. But docs live on a branch apart from the code, code landed for two days with no docs change, and the docs branch carries product code main lacks (B4). |

## 2. Completeness against main

How I built the list: commands and options from main's generated `docs/reference/commands.md` (a test keeps it equal to the grammar); sources from `crates/biomcp-types/src/source.rs` and the adapter declarations; MCP tools and actions from main's `docs/configuration.md:77-89`; settings from `crates/biomcp/src/config/file.rs`.

| Thing on main | Count | Documented on docs branch? |
| --- | --- | --- |
| Command sections (`## biomcp ...`) | 247 | Yes, all 247, same names. |
| Options and positional arguments | 692 | Yes, all 692 by name. The descriptions of about 12 are stale (section 3). |
| Root help command list | 20 on main | Docs branch lists `saved` at the root; main's root help does not (`docs/reference/commands.md:18-38` on main). This is docs-branch product code not yet on main (B4). |
| Data sources | 69 | 68. **dbSNP is missing**: no source page, not in `reference/data-sources.md`, `site.json` says 68 (`site/src/data/site.json:12`), and `reference/commands/get-variant.md:14` omits it. |
| MCP typed tools and actions | 13 entity tools + `biomcp`, `help`, `search`, `fetch`, `saved` | Yes. `reference/mcp-server.md` table matches main action for action. |
| Entities | 19 | 19 in `reference/entities.md`; only 18 entity guide pages. **`grant` has no `user-guide/grant` page.** |
| Config settings | 40 | 39. **`drug_name_lookup_seconds` is missing** from `reference/settings.md` (added on main by 1431; `crates/biomcp/src/config/file.rs`, `docs/configuration.md:223` on main). |
| Reply schemas | 329 files | 168 changed on main (161 gain `dbsnp` in the source list); the schema pages will regenerate. |

Documented things that no longer exist or behave differently on main are listed in section 3. I found no documented command, option or source that main has removed.

Not checked by me: sections per `get` command were compared only through the option and help text diff, which showed no section added or removed.

## 3. Staleness against main

### What the docs branch is missing

29 commits, 1,364 files, of which the docs-relevant ones are: 1416, 1417, 1418, 1420, 1421, 1422, 1426, 1427, 1428, 1429, 1430, 1431. **17 files were changed on both sides** and will conflict or need a hand merge: `crates/biomcp/src/help.rs`, `crates/biomcp/typed_front_map.rs`, `crates/biomcp-types/src/drug/command.rs`, `crates/biomcp-types/schemas/drug-get-command.json`, `docs/cautions.md`, `docs/configuration.md`, `docs/development.md`, `docs/reference/commands.md`, `Makefile`, `ROADMAP.md`, `release/secrets.ignore.jsonl`, `scripts/test_docs.py`, `scripts/test_wait_audit.tsv`, two ratchet tests, `sdlc/planning/architecture.md` and the 2026-12-08 review record. In `typed_front_map.rs` the docs branch says "Article: PMID/PMC text" and main says "Article: text by PMID"; the docs branch wording is the correct one since 1423.

### Generated pages that are wrong today (regeneration after the merge fixes them)

| Page and line | Says | Main says |
| --- | --- | --- |
| `site/.../reference/settings.md:51` | `sync_timeout_seconds` default 120 | 600 (`crates/biomcp-fetch/src/config_default.rs:29`) |
| `reference/commands/sync.md:13` | "(default 120)" | "Most finish in seconds; ddinter takes about a minute and gtr (252 MB) one to five minutes… (default 600)" |
| `reference/commands/search-diagnostic.md:43` | `--gene`: "Exact gene symbol… without alias expansion" | "Gene symbol, alias or previous symbol. Looked up in HGNC first" |
| `reference/commands/search-protein.md:27` | "Exact source gene field, without identifier inference" | HGNC lookup first |
| `reference/commands/search-cell-line.md:29` | "as the source writes it" | HGNC lookup first |
| `reference/commands/search-trial.md:39` | `--exact-condition` is case-sensitive | "BioMCP also searches other letter cases and names them" |
| `reference/commands/get-drug.md` input row | Old ranking text | "Labels: own name, FDA reference, packager, newest; several products partial…" |
| `reference/commands/get-variant.md:14` | No `dbsnp` | `dbsnp` listed |
| `reference/commands/protein-features.md:13`, `protein-isoforms.md:13`, `protein-structures.md:13` | Sources: uniprot | Sources: hgnc, uniprot |
| `reference/commands/article-citations.md:13`, `article-references.md:13` | icite, pubmed, semantic-scholar | adds europepmc |
| `reference/data-sources.md:10`, `site.json:12` | 68 sources | 69 |
| `docs/reference/commands.md` (repo copy) | All of the above, plus about 60 short "…; help search X" lines main removed | — |

The build will refuse to finish until `site/src/data/sources.yaml` gains a `dbsnp` entry with `limits` and `guide` (`site/scripts/gen-reference.mjs:810`), so the dbSNP page cannot be forgotten.

### Hand-written pages that are wrong today

| Page and line | Says | Why it is wrong on main |
| --- | --- | --- |
| `site/.../how-to/companion-diagnostics.mdx:49` | "`--gene` matches GTR's gene symbol exactly" | 1427: alias and previous symbol resolve through HGNC. Also no word on the PDL1/CD274 notice (1430) or how long `sync gtr` takes (1429 asked for this). |
| `how-to/pgx-guidelines.mdx:52` | "`--gene` takes the exact symbol" | 1427. |
| `genes-and-proteins.mdx:21` | "variant and cBioPortal study searches try it when the typed gene finds nothing" | 1421/1427: every gene-taking command looks the gene up first; an alias shared by several genes gives `partial` with candidates. |
| `genes-and-proteins.mdx:41` | "`get protein` takes a UniProt accession" | 1417/1421: a gene symbol gives the same answer as its accession. |
| `how-to/annotate-variants.mdx:28`, `user-guide/variant.mdx:15` | `get variant` takes an rsID, CAid, ClinVar ID or HGVS | 1417: also a gene with a variant name through ClinVar's names (`CFTR F508del`), and a merged rsID is followed through dbSNP. |
| `drugs-and-safety.mdx:41-59` | Describes the MyChem ranking only | 1420/1426/1428/1431: one resolver for get and every search; combination brands such as Excedrin Migraine answer `partial` naming the ingredients; a code or class word answers `absent` with what was tried; an unfinished lookup is `partial` ("name lookup ran out of time"). |
| `drugs-and-safety/labels.mdx:35-45` | Rule not stated beyond "says which and why"; minoxidil and Wellbutrin examples recorded before 1422 | 1422: own name, then FDA reference product, then original packager, then newest; several products give `partial` with candidates. The two examples and the sentences about "26 of the 279 labels" and `TOPICAL` must be re-read after re-recording. |
| `results.mdx:47` | Same minoxidil example and sentence | Same. |
| `reference/envelope.md:26` (from `site/src/data/envelope.yaml`) | Search: "A source that was skipped on purpose does not change the status" | 1416: a search widened by drug names is `partial` when the name source was turned off or skipped. |
| `docs/cautions.md:29` (docs branch) | "When the lookup cannot finish, the search runs on the typed name; the reply can still be `complete`"; "An ambiguous name is searched as typed" | 1416/1420/1431: `partial` with the reason. |
| `docs/configuration.md:156-158` (docs branch) | default 120; "GTR… can need more than 120 seconds" | 600. Conflicts with main's rewrite. |
| `how-to/find-trials.mdx` | Nothing on `--condition-id` being the stable form, the free-text notice, or country aliases | 1418/1430 add these; an omission, not an error. |

### Stale on main itself (the merge will not fix these)

- `release/notes.md:94` (both branches): "A generic name picks the brand-name NDA or BLA label, then the label with the most indications". 1422 removed exactly this kind of rule.
- `release/notes.md:97`: the "original packager" rule is described as the whole rule; it is now step three.
- `release/notes.md:229`: `sync_timeout_seconds` "120 seconds by default".
- `release/notes.md:163` on main: "A batch get that finds only some inputs says `partial`". The code says `complete` (`crates/biomcp-query/src/status.rs:339-352`). The docs branch has the correct sentence, so the merge must keep the docs branch side.
- `docs/cautions.md:21` on main: "The reply can still be complete" for an unfinished name lookup, which contradicts main's own `docs/configuration.md:223`.
- No release note mentions dbSNP, merged rsIDs, legacy variant names, the gene name rule or the single drug resolver.

### Is 1432's scope enough?

1432 covers the merge, the name-rule pages, dbSNP "wherever sources are listed", draft language and re-recording. It misses or leaves unclear:

1. The repo docs outside the site: `release/notes.md`, `docs/cautions.md`, `docs/configuration.md`, `docs/upgrade.md`, `docs/recipes.md`. 1432 speaks only of "the docs site".
2. The new `drug_name_lookup_seconds` setting.
3. The search status rule in `envelope.yaml` (1416 changes it).
4. The specific how-to lines above for 1427 (`companion-diagnostics.mdx:49`, `pgx-guidelines.mdx:52`) and 1417 (`annotate-variants.mdx:28`, `genes-and-proteins.mdx:41`); 1425's page list predates those tickets.
5. Resolving the 17 two-sided files, and which side wins in each.
6. The release order question (B4).
7. `ROADMAP.md` (S3), which is public and linked from the README.
8. The hosted-versus-own-server source rule (S1).
9. Its own proof bar of "A or better" (S6), and its BioData retitle item, which is already done (`site/scripts/gen-biodata.mjs:257`, commit `9621011af`).

## 4. Clean

Scan of `site/src/content`, `site/src/data`, `site/questions`, `site/examples` (notes, not outputs), `README.md`, `CHANGELOG.md`, `LICENSE`, `CITATION.cff`, `server.json`, `manifest.json`, `.claude-plugin/`, `skills/`, `docs/`, `release/notes.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `AGENTS.md`.

**Site pages, skills, help text, CHANGELOG, server.json, manifest.json: clean.** No "draft", TODO, TBD, "coming soon", lorem, "pending review", private project name, machine name, job ID, internal path, ticket number or mail ID. Every "placeholder" hit is the generated phrase "replace the placeholder with your retained value" or a real instruction. The site's own word list rejects "coming soon" at build time (`site/src/data/words.json:12`).

What is not clean:

| Where | What |
| --- | --- |
| `ROADMAP.md` (linked from `README.md:78`) | About 25 links into `sdlc/tickets/` with ticket numbers (lines 19, 51, 57, 58, 145, 176, 197, 297-299, 319-321, 342-344, 434, 465-469); ten claims of "accepted by clinical review" or "recorded clinical review" (lines 254, 277, 293, 297, 299, 319, 321, 342, 344, 364, 388); unticked boxes for release work (58, 59, 467-469); line 469 describes appending "this repository's history" to the public repository. |
| `site/.../reference/data-sources.md:16` (from `crates/biomcp-adapters/src/pgx_sources.rs:6`) | Terms text reads "captured policy was a JavaScript shell", a reviewer's working note. |
| `reference/data-sources.md:19` (from `crates/biomcp-adapters/src/who_pq/mod.rs:14`) | "export-specific reuse grant unverified". |
| `getting-started/use-the-mcp.mdx:34` | "the build of this page ran none of these app steps". |
| `getting-started/mcp-clients/chatgpt.mdx:30` | "BioMCP has no ChatGPT connection steps, and none ran for this page." |
| `getting-started/remote-http.mdx:63` | "give every core process the same `BIOMCP_TRIAL_CONTINUATION_KEY` through private deployment configuration": "core" is an internal name. |
| `reference/mcp-server.md` (tool-limit paragraph) | "Run `make catalog-size`", a developer command in user reference, and a bare link labelled "Typed budget configuration". |
| `README.md:76` | "The documentation check does not run the exact `uv tool install biomcp-cli`…": a note for developers, first line under Develop. |
| `site/examples/src-litsense/unverified`, `src-variantvalidator/unverified` | Reader-facing notes spell reasons `deadline_exceeded` and `rate_limited`; the product spells them `deadline-exceeded` and `rate-limited`. |
| `AGENTS.md:3` | Points to `sdlc/plan.md`. Harmless if `sdlc/` ships; odd if it does not. |

No page asks for or promises clinical review except `ROADMAP.md`.

### Known open questions for Ian: exact current state

- **LICENSE** (`LICENSE:3`, same on both branches): "Copyright (c) 2025 Ian Maurer". `manifest.json` author is "GenomOncology" (`https://genomoncology.com`); `.claude-plugin/marketplace.json` owner is "GenomOncology" with `support@genomoncology.com`; `CITATION.cff` authors are Ian Maurer, Justin Yeakley and Anibee Zingalis; `Cargo.toml:9` licence MIT. So the holder (a person, year 2025) and the manifests (the company) still differ.
- **CITATION.cff**: version 1.0.0, no `date-released`. **CHANGELOG.md**: heading `## 1.0.0` with no date. Main's `docs/development.md` says the tag workflow refuses a release without both.
- **Privacy** (`biomcp-hosting/src/pages/privacy.html`): "Effective December 8, 2026"; operator "GenomOncology LLC"; runs on AWS us-east-1; sign-in through Stytch with Google; operational logs kept 30 days; "not intended for anyone under 16"; address "GenomOncology LLC, 1138 West 9th Street, Suite 400, Cleveland, OH 44113".
- **Terms** (`terms.html`): "Effective December 8, 2026"; minimum age 16; "Ohio law governs these terms. Disputes will be resolved by binding arbitration in Cuyahoga County, Ohio, under JAMS Streamlined Rules"; same address; restricted mode stated.
- **Support** (`support.html`): "Monday to Friday, 9 a.m. to 5 p.m. US Eastern, excluding US holidays… best effort". The technical contact shown is `support_email` from `config/service.json`, currently a personal work address, while the plugin marketplace file gives `support@genomoncology.com`.

## 5. Understandable: the first-run path

Walked by reading: landing page → install → first question → connect (hosted and own server) → keys → source rules → troubleshooting.

Where a new reader is stuck or misled:

1. **Hosted users are told the wrong source set.** `use-the-mcp.mdx:13` says the connected app can look things up "in 68 public sources", then leads with the hosted service. The hosted terms say "Hosted BioMCP runs in restricted mode and uses only sources whose terms allow commercial use. A source key never enables a noncommercial or license-gated source" (`terms.html`). No docs page says this. `sources/index.mdx:17` says "Every source is on by default". A hosted reader who follows `drugs-and-safety/interactions` (DDInter), the ClinPGx annotations in `pgx-guidelines.mdx`, Semantic Scholar citation features, ORCID, WHO diagnostics or OncoKB will get a skipped source with no page explaining why. The only hint is `use-the-mcp.mdx:70`, which is about keys.
2. **The landing page's "Connect an agent" button leads to the own-server page.** `index.mdx:19-21` sends the hero button to `mcp-clients/`, whose first requirement is "BioMCP installed" (`mcp-clients.mdx:16`). The hosted route, which needs no install, is reachable only from the last paragraph (`index.mdx:57`) and the first sidebar item.
3. **"Hosted" means two things.** `use-the-mcp.mdx` uses "the hosted service" for biomcp.org. `mcp-clients.mdx:41` ("A hosted server exposes `saved` when started with `--saved-folder`"), `api-keys.mdx:26` ("describes hosted credentials… [Hosted setup]"), `agent-skill.mdx:39` and `user-guide/trial.mdx:21` use "hosted" for a server the reader runs with `--hosted`.
4. **Keys page opens with operator material.** `api-keys.mdx:24-26` explains `tier`, `fallback` and `no-fallback` before "Set a key", and does not say that the hosted service takes only NCBI, NCI and openFDA keys (that fact is only on `use-the-mcp.mdx:70,207`).
5. **README and site lead with different install commands.** README: `uv tool install biomcp-cli` (`README.md:9`), with no note that `uv` must be present. Site: `curl -fsSL https://biomcp.org/install.sh | bash` (`site.json` `install.script`, the default of `InstallLine.astro`). Both are valid; a reader comparing them may wonder which is "the" install.
6. **No path from the docs to the hosted privacy policy or terms.** The docs tell the reader to sign in with Google (`use-the-mcp.mdx:26`) but link only `/connect`, `/account` and `/support`. In the other direction, the hosted header (`brand-header.html`) has no Documentation link.
7. **Commercial versus academic rule.** The rule itself is stated consistently on the own-server side: `README.md:13`, `sources/index.mdx:17,43-55`, `config-file.mdx:23-30` all say turn off `noncommercial` and `licensed`. The gap is only the hosted side (item 1). `reference/settings.md:27` documents `hosted_max_use` (default `academic`) with no plain sentence on what the three values admit.

Where docs and hosting pages agree (checked word for word): the connection address `https://biomcp.org/mcp`; the Claude, ChatGPT, Claude Code and Amazon Quick steps (`use-the-mcp.mdx:36-64` against `home.html`); the test question; Google sign-in; the three hosted keys NCBI, NCI and openFDA (`src/account/render.rs:104-110`); `/connect`, `/account`, `/support` exist as hosted routes (`src/pages/public.rs:53-98`); the support page's link to `https://biomcp.org/troubleshooting/` resolves on the new site (the earlier broken link is fixed); `/` serves the docs home on the main address and `/connect` the connect page (`public.rs:132-144`). No docs page or redirect uses a path the hosted service owns.

## 6. Searchable

- **Tool and index.** Starlight's built-in Pagefind (`pagefind` 1.5.2 in `site/package-lock.json`). It is on by default and nothing in `astro.config.mjs` turns it off. The index is written to `dist/pagefind/` during `astro build`; there is no separate search service. The 404 page has its own search box that queries the same index (`NotFoundSearch.astro`) and is itself excluded (`404.mdx:10`).
- **BioData.** Family pages wrap their type sections in `data-pagefind-ignore` and the build fails if a field name reaches the index (`scripts/check.mjs:197-210`). This meets 1400's "do not bloat search".
- **Duplicate titles.** None among the 583 committed pages. The BioData family pages are already titled "BioData: Drugs" and so on (`gen-biodata.mjs:257`), with the short name kept only as the sidebar label. The "two pages titled Drugs" note is resolved.
- **Descriptions.** Every page has one. 23 groups of schema pages share a description that differs only after the first 80 characters (for example four `get drug` schema pages); search snippets for those will look alike.
- **Ranking.** No weighting is set. 479 of 583 pages are generated reference or source pages, so a search for "drug" or "trial" may list command and schema pages above the guides. Only a build and a browser can show this.
- **Sitemap, robots, llms files.** All are written at build time and the build fails without them (`scripts/host-files.mjs`, `scripts/check.mjs:262-264`, `scripts/agent-files.mjs`). `llms.txt` follows the llmstxt.org shape and links to the Markdown twins; `llms-full.txt` now holds guides only with a 1,000,000-byte cap, and the reference moved to `llms-reference.txt`. `README.md:38` links `llms.txt`.
- **Headings.** Heading anchors used by links all resolve (see section 7). Old anchors are kept with explicit `<span id>` tags.

## 7. Navigation and links

- **Broken internal links or anchors:** none found. A script resolved 5,715 internal links and anchors across the 583 pages and the data files that render into them. Limits: my anchor rule approximates Starlight's, and BioData links were skipped because those pages are generated at build.
- **Orphans:** none. Every page has at least one incoming link from another page.
- **Sidebar entries pointing nowhere:** none; every explicit slug in `product.config.mjs` has a page. `biodata` is auto-generated at build.
- **Pages missing from the sidebar (21 hand-written, plus the 15 answers by design):** `how-to/saved-work`, `concepts/glossary`, the eight per-client pages under `getting-started/mcp-clients/`, `getting-started/api-keys/config-file`, `troubleshooting/usage-errors`, `troubleshooting/local-failure`, `drugs-and-safety/labels`, `interactions`, `adverse-events`, and the four `how-to/find-articles/*` pages. They are reachable only from their parent page.
- **Repo docs:** every relative link and heading anchor in `README.md`, `CHANGELOG.md`, `docs/*.md`, `release/notes.md`, `CONTRIBUTING.md`, `skills/SKILL.md` and `ROADMAP.md` resolves on the docs branch.
- **Redirects:** 139 redirects and 201 old addresses are listed; the build checks them. None collides with `/connect`, `/account`, `/support`, `/tools`, `/privacy`, `/terms` or `/mcp`.

## Findings, ranked

### BLOCKS 1.0

**B1. The docs branch must merge main and regenerate.** Evidence: section 3, first two tables. *Ticket (already 1432; add detail):* "Merge main into the docs branch and regenerate the reference". What is wrong: 29 commits unmerged, 17 two-sided files, about a dozen stale command pages, no dbSNP page, source count 68, missing setting. Where: `docs/reference/commands.md`, `site/src/content/docs/reference/**`, `site/src/data/{site.json,sources.yaml,config-defaults.yaml,config-settings.yaml}`. Fixed when: `git merge-base --is-ancestor origin/main HEAD` holds; `make docs-check site-build` pass; `reference/settings.md` shows 600 and `drug_name_lookup_seconds`; `/sources/dbsnp/` exists; a grep for "without alias expansion", "as the source writes it" on `--gene`, and "(default 120)" finds nothing.

**B2. Hand-written pages contradict main.** Evidence: section 3, third table. *Ticket (part of 1432; name the lines):* "Correct the eleven hand-written statements the name rules changed". Fixed when: each row in that table is rewritten and a reviewer running the named command on main sees the page agree; `envelope.yaml`'s search rule mentions the skipped name source.

**B3. Recorded examples predate main.** `site/examples/*/ran`: 154 on 2026-12-03, 64 on 2026-12-08, 11 on 2026-10-27. *Ticket (in 1432):* "Re-record every site example on the merged head and re-read the prose beside each changed one". Fixed when: every `ran` file carries the release-candidate date, and the sentences beside `label-by-name`, `label-brand-prefix`, `drug-own-name`, `drug-antibody` and `drug-chembl-fallback` match their new output.

**B4. The release tag and the docs must come from the same code.** The docs branch changes 30 product files main lacks (`git diff cc7514d4c...8fc8c49c8 --stat -- crates`): help text for `get drug`, `saved` in the root command list, saved help, article help, the reference contract. `sdlc/plan.md` says "land the docs, tag the release"; ticket 0401 says main takes the site "immediately after successful 1.0 publication". If the tag is cut first, the published reference describes help text the 1.0 binary does not print. *Ticket:* "Fix the release order: docs branch lands on main before the tag". Fixed when: plan and 0401 state one order, and the tagged commit contains `site/` and passes `make site-build` against its own binary.

**B5. Release notes and repo docs are wrong on main and outside 1432's stated scope.** `release/notes.md:94,97,229` (both branches), `:163` and `docs/cautions.md:21` on main, `docs/cautions.md:29` and `docs/configuration.md:156-158` on the docs branch. The label line describes a choice by "most indications", the kind of rule Ian had removed. *Ticket:* "Bring release notes and repo docs in line with the name rules". Fixed when: the notes state the 1422 rule, the 600-second default, `complete` for a mixed batch get, and carry entries for dbSNP and merged rsIDs, legacy variant names, the gene name rule and the single drug resolver; no file says an unfinished name lookup "can still be complete".

**B6. Hosting still pins old docs and old core** (known; hosting 0058). `config/documentation.json` pins docs commit `dc6a2054`, 33 commits behind the docs tip; `config/service.json` pins core `00269b1c`. *Ticket exists.* Fixed when both name the release commits and biomcp.org serves `/install.sh` and the new site.

### SHOULD FIX BEFORE 1.0

**S1. Say which sources the hosted service leaves out.** *Ticket:* "Tell hosted users what restricted mode means". Wrong: `use-the-mcp.mdx:13` promises 68 sources to a reader about to use a service that excludes the noncommercial and licensed groups; no page explains it. Fix: one short section on `use-the-mcp.mdx` and one sentence on `sources/index.mdx`, naming the excluded sources (ClinPGx, DDInter, Semantic Scholar, ORCID, WHO diagnostics, WHO prequalification, OncoKB, AlphaGenome) and the reason shown in the reply. Fixed when a reader can learn from the docs why DDInter is skipped on biomcp.org, and the wording matches `terms.html`.

**S2. Link the docs and the hosted pages both ways.** *Ticket (docs and hosting):* "Add privacy and terms links to How to use the MCP, and a Documentation link to the hosted header". Fixed when `use-the-mcp.mdx` links `https://biomcp.org/privacy` and `/terms`, and `brand-header.html` links the docs home.

**S3. Clean or replace ROADMAP.md.** *Ticket:* "Make ROADMAP.md fit for the public repository". Wrong: ticket links, ten "clinical review" claims, unticked release boxes. Ian: no page should promise clinical review. Fixed when the file has no `sdlc/tickets/` link, no "clinical review" phrase and no open box for work that is done, or the README no longer links it and it is removed.

**S4. Remove process language and internal notes from reader-facing text.** *Ticket:* "Remove internal wording from seven public places". Where: the table in section 4 (two `data-sources` terms strings in the adapters, `use-the-mcp.mdx:34`, `chatgpt.mdx:30`, `remote-http.mdx:63`, `mcp-server.md` `make catalog-size`, `README.md:76`, two example notes). Fixed when a grep for "JavaScript shell", "unverified" in terms text, "ran none", "none ran", "core process", "make catalog-size", `deadline_exceeded` and `rate_limited` over public files is empty.

**S5. Ian's open facts.** LICENSE holder, release date in `CHANGELOG.md` and `CITATION.cff`, one support address, and confirmation of the privacy and terms facts listed in section 4. *Ticket:* "Record Ian's answers and apply them". Fixed when `LICENSE`, `manifest.json` and the marketplace file name the same owner, and the dated headings exist.

**S6. Change 1432's proof.** It requires "a fresh docs-review pass graded A or better". A needs 27 of 30; Examples, Surface parity and Upkeep cannot reach 3 without a gate that runs every example, a same-task view across CLI and MCP, and versioned docs. Ian's 2026-12-03 rule (ticket 0401) was "make a one-time punch list and fix them and then be done". Also drop the BioData retitle item, which is done. *Ticket edit:* "1432 is done when this report's B and S items are fixed and the builds pass". 

**S7. Put the missing pages in the sidebar and add the grant guide.** *Ticket:* "List saved work, the glossary and the client pages in the sidebar; add `user-guide/grant`". Fixed when `how-to/saved-work` and `concepts/glossary` appear in `product.config.mjs`, the per-client pages sit under "Connect an agent", and the Entities group shows 19 pages.

**S8. Use "hosted" for one thing, and reorder the keys page.** *Ticket:* "Separate 'the hosted service' from 'a server you run with --hosted'". Where: `mcp-clients.mdx:41`, `api-keys.mdx:24-26`, `agent-skill.mdx:39`, `user-guide/trial.mdx:21`, `reference/mcp-server.md:92`. Fixed when those say "a server you run with `--hosted`" or similar, "Key tiers" sits after "Set a key", and `api-keys.mdx` states the three keys the hosted service takes. Also point the landing page's "Connect an agent" button at `use-the-mcp/`.

### AFTER 1.0

- **A1. Search ranking.** Weight guides above generated reference pages if a browser check shows reference pages crowding results. Ticket: "Check ten common searches in a built site and set Pagefind weights".
- **A2. Two sets of docs.** `docs/configuration.md`, `docs/upgrade.md`, `docs/cautions.md` and `docs/recipes.md` repeat facts the site also holds, and both drifted this week. Ticket: "Make the repo docs short pointers to the site, or generate both from one source".
- **A3. CLI-only examples.** Hand-written guides never show the typed MCP call beside the command. Ticket: "Show the typed call for the first example on each capability guide".
- **A4. Live examples are not gated.** Ticket 0401 already names a nightly `make site-live-check`; schedule it once the site is on main.
- **A5. Schema page descriptions.** 23 groups share near-identical descriptions; make each name its schema.

### NO ACTION

- Internal links, anchors and orphans: none broken or missing.
- Duplicate page titles: none; BioData retitle already done.
- Command, option, MCP tool and action lists: match main by name.
- The 1425 fixes are present: OLS default wording (`sources/ols.mdx:16`), FAERS roles (`faers-reports.mdx:34-36`), `--fields` (`reference/global-options.md:22`), real examples on the seven source pages, the status rule and a `partial` example, the tool counts, saved work.
- Hosted connect steps, address, sign-in and key names match the docs. The hosted support link to troubleshooting is fixed. The hosting image now defaults to the new docs (`Dockerfile:5`).
- Site pages, skills, help text, CHANGELOG, `server.json` and `manifest.json` hold no draft marker or internal name.

## What only a build or a live run would prove

- That the site builds at all on the merged head, and that Astro's own anchors match my reading.
- Search behaviour: that the index is produced, what a query returns and in what order.
- The contents of `llms.txt`, `llms-full.txt` (and its size), `llms-reference.txt`, the sitemap and each Markdown twin, and that the twins match the HTML.
- The BioData pages and their filter.
- Every example's current output on main. I ran none.
- Install and upgrade on real 1.0 packages (PyPI, Homebrew, installer script, container, `.mcpb`), and that biomcp.org serves `/install.sh`.
- Outside links (193 on hand-written pages) and the third-party app menus in the hosted steps.
- How the 17 two-sided files actually merge.

## Could not determine

- Whether `sdlc/` ships in the public repository. `ROADMAP.md:469` implies the history is appended to it, which would make ticket numbers, job IDs and machine names in `sdlc/` public; that folder is outside the docs-review scope and I did not scan it.
- Whether the blog post dates (most read 2026-10-27, including a 2025 talk) are the original publication dates.

## Keep

The shared fact file and `<Fact>`; generated command, schema, source and settings pages checked against the program; recorded examples with their run date; the build's link, anchor, orphan, old-address, word-list and status-claim checks; the privacy warning on every entry page; the plain status table and the "A good answer…" notes on `use-the-mcp.mdx`; the split of `llms-full.txt` from `llms-reference.txt`.
