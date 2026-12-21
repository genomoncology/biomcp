# BioMCP docs review, 2026-12-08

## Grade

**B, 80% (24 of 30). Provisional.** No cap applied. Two things make it provisional. First, the 1.0 packages are not published yet, so I could not walk the install step on a shipped release. Second, I read 14 pages in full and about 150 more in targeted reads for the feature check, which is less than the skill's 20% full-read sample of the 597-page site.

Two things block launch that are not on the site. The hosted service would still serve the old docs, and it runs a BioMCP build four days older than main (fixes 1 to 3). Most problems on the site itself are omissions. The site has three blocking errors (fixes 4 to 6).

## Snapshot

- Docs line: `origin/ticket/1406-how-to-use-the-mcp` at 159a953. It is built here with `make site-build` (job j58396, exit 0): 597 pages, 10,135 anchors, 137 redirects and 201 old addresses checked, 733 Markdown twins, `llms.txt`, and a 2.6 MB `llms-full.txt`.
- Code: `origin/main` at f85b373. Job j58398 built the binary and dumped `biomcp help` for every command and entity. It also listed the MCP tools in default and typed mode and ran 13 live commands.
- Hosting: the hosting repository at 68d6d11, `src/pages/`.
- Target site: https://biomcp.org (not yet serving this build).
- Pages read in full: README.md (both branches), index.mdx, getting-started/use-the-mcp.mdx, installation.mdx, first-query.mdx, mcp-clients.mdx, results.mdx, changes.mdx, drugs-and-safety.mdx (identity part), drugs-and-safety/labels.mdx, user-guide/drug.mdx, docs/reference/mcp-tools.md, `llms.txt`, and hosting home.html, support.html and tools.html.
- Targeted reads: about 150 pages across how-to, reference, explanation and tutorial pages, and the sources, user-guide and reference/commands pages, done for the 174-feature check in the appendix.
- Examples run live on main: the three README commands (`get gene KRAS` gives HGNC:6407 and complete, as the README shows; `search article 'AKT1 E17K'`; `search trial --condition melanoma`). Also run: `get drug hydrocortisone`, `calcium`, `trastuzumab` and `Herceptin`; `search article --drug hydrocortisone|Cortef --disease "adrenal insufficiency"`; `get drug minoxidil|Wellbutrin label --label-section boxed_warning`; `get article PMC6711238`; and `get variant rs113488022`. All matched today's ticket outcomes:
  - hydrocortisone opens its own record, and the reply gives the reason.
  - trastuzumab and Herceptin both come back complete, opening the same GtoPdb-keyed antibody record.
  - hydrocortisone article search counts 6,082 and Cortef 4,668, so neither is zero any more.
  - minoxidil comes back `partial`, saying 26 of 279 labels carry the section and showing `route`.
  - Wellbutrin matches WELLBUTRIN XL by prefix.
  - PMC6711238 opens.

## Dimensions

| Dimension | Score | Evidence |
| --- | --- | --- |
| First success | 3 | The README's first screen gives what it is, one install line, `biomcp get gene KRAS` and its output. That command ran live on main with the README's fields (HGNC:6407, complete). The quickstart is five steps with recorded output. Install itself was not walked: no 1.0 package is published. |
| Truth | 2 | The entry pages match main. Several deeper claims are false after this week's changes: `progressive-disclosure.mdx:13` says "never by a fallback"; the error-codes exit 0 row says what a partial reply names; `get drug` help says "Others use search order"; `saved` help says "command line only"; `ols.mdx:16` calls OLS the default disease source. The 197 recorded examples were run on 2026-12-03 or earlier, before 1409 to 1423. |
| Examples | 2 | 197 examples, each with recorded output; the build compares the exact ones byte for byte. 73 of 174 features have an example on a hand-written page, 54 only on a reference page, and 47 none. No example shows a `partial` reply. Seven source pages' only example is a `health` probe. |
| One goal per page | 3 | Every page declares its `kind` (510 reference, 39 how-to, 4 tutorial, 3 explanation, 15 answer). Pages of each kind follow one shape: goal, requirements, steps, verify, next. |
| Findability | 3 | Task-named sidebar (Start, Understand, Capabilities, Set up and run), Pagefind search, and an orphan, anchor and redirect check in the build. The JSON help carries `docs_url`. Gaps: saved work has no guide page, and the hosted support page links to a page that does not exist (fix 2). |
| Reference completeness | 2 | Command and schema pages are generated from the grammar, and a test checks them (`reference_matches_grammar`). But `--fields` is hidden from help (`crates/biomcp/src/grammar/process_arguments.rs:44-48`), so it has no entry, and `saved` is missing from the root command list in `biomcp help`. |
| Surface parity | 2 | The CLI is documented throughout. MCP typed mode is covered in `reference/mcp-server.md` and `docs/reference/mcp-tools.md`. The hand-written pages show CLI commands only, with no matching typed call. The home page and the changes page say the server has "3 tools", but the hosted service, which the "Use the MCP" page leads with, offers 17 typed tools. |
| Clarity | 2 | The hand-written pages are plain and short and contain no internal names (scan: no private project, path or ticket names on the site, README or docs). Lapses: the help text in reference cells is dense; `biomcp help --format md` prints `&lt;id&gt;` and `sync\_timeout\_seconds` to the terminal; the glossary has no entries for the status values. |
| Agent readiness | 3 | `llms.txt` has the llmstxt.org shape: H1, blockquote, spine, sections and Optional. There is a `llms-full.txt` and a `.md` twin for every page except 404. Pages carry `rel="alternate" type="text/markdown"` (the build checks this), plus View Markdown and Copy Markdown on each page, Pagefind, and stable anchors. One concern: `llms-full.txt` is 2.6 MB, which is more than most agent contexts can hold. |
| Upkeep | 2 | The build is strict: examples, a reference check against the grammar, links, anchors, orphans and old addresses. There is a changelog and an upgrade page. But the docs live on a branch while the code lands on main. Today's fixes 1409 to 1423 landed with no docs change, and their help text went stale. The build re-checks only exact examples, so live examples drift without notice. |

## Ranked fixes

The fixes are ordered by harm to the reader: misled first, then stuck, then slowed. Paths starting `site/` and `docs/` are in this repository, and `src/` and `config/` paths are in the hosting repository.

| # | Blocks launch | File and line | What the reader hits | Smallest fix |
| --- | --- | --- | --- | --- |
| 1 | **Yes** | hosting `Dockerfile:5` (`DOCUMENTATION_VARIANT=legacy`), `config/documentation.json:3` (pins docs commit 2b58e33) | biomcp.org keeps serving the old docs, so none of this site ships. | Publish the 1.0 site build from the release commit and drop the legacy default. Hosting ticket 0160 already names this. |
| 2 | **Yes** | hosting `src/pages/support.html:7` | "Troubleshoot BioMCP setup" links to `https://biomcp.org/get-started/troubleshooting`, which the new site does not have and does not redirect. | Link `https://biomcp.org/troubleshooting/`, or add a redirect in `site/src/data/redirects.json`. Ticket 0160 names this too. |
| 3 | **Yes** (release step) | hosting `config/service.json:17` (`biomcpCommit` 00269b1c, from 1405 on 2026-12-04, 25 commits behind main) | "Use the MCP" sends readers to the hosted service first. That service lacks 1409, 1410, 1411, 1414 and 1423, so its replies differ from the docs and from the CLI. | Deploy the release commit before launch. |
| 4 | **Yes** | `site/src/content/docs/concepts/progressive-disclosure.mdx:13` | A page on the reading spine says "every source is chosen by you, never by a fallback". On main, `get drug` falls back to ChEMBL when MyChem fails, and a label lookup falls back to a brand-prefix match or the generic. | Say that an explicit `--source` never falls back, and that a default identity lookup may, saying so in `name_resolution` and in `partial`. |
| 5 | **Yes** | `site/src/data/envelope.yaml:5-9` (renders into results.mdx:39 and reference/envelope.md:17-22); `site/scripts/gen-reference.mjs:951` (error-codes exit 0 row) | The status rules are incomplete. The site never says that a stale or syncing source makes a reply `partial`, never names the `incomplete` list that says where a partial is short, and claims "a partial result names the sources that failed or were skipped". That claim is false for the minoxidil label reply, where no source failed. This branch also cut the full rule from `docs/cautions.md:17-19`, so after the merge it lives nowhere. | Bring the main `docs/cautions.md` "Partial replies" rules (status.rs:4-14) into the envelope reference. Rewrite the exit 0 row: "`incomplete` lists what a partial reply is missing." Add a partial example (minoxidil boxed_warning) to results.mdx. |
| 6 | **Yes** (release step) | `site/examples/*/ran` (183 runs on 2026-12-03, 11 on 2026-10-27) | Recorded outputs predate today's drug, label and article fixes. Live examples are not re-run by the build check (`--exact-only`). | Run `npm run examples` on the release commit after the docs branch merges, and commit the outputs. |
| 7 | No | `site/src/content/docs/drugs-and-safety/labels.mdx:11-31` | The page shows only a read by set ID. It never says that a name lookup chooses one of many labels and explains its choice, shows `route`, matches a brand by prefix (WELLBUTRIN XL), or returns `partial` with "26 of 279 labels carry it". | Add a "Look up a label by name" step with `get drug minoxidil label --label-section boxed_warning` and how to read `name_resolution`, `hint` and the `next` reads. |
| 8 | No | `site/src/content/docs/drugs-and-safety.mdx:25`; `crates/biomcp-types/src/drug/command.rs:24` (help, generated into reference/commands/get-drug.md:45 and docs/reference/commands.md:3424) | The help says MyChem names resolve in "search order". Since 1409 a record carrying the exact name beats a higher-scored salt (hydrocortisone, prednisolone). Antibodies such as trastuzumab and Herceptin open GtoPdb-keyed MyChem records (1410). Neither appears on any page. | Change the help sentence to the ranking the reply states. Add one sentence and a `get drug hydrocortisone` example to the drugs page. |
| 9 | No | `crates/biomcp/src/saved_help.rs:123`; root command list in `biomcp help`; `site/src/content/docs/getting-started/mcp-clients/what-the-tool-can-change.mdx:12-18` | Saved work is described as "command line only", but the typed MCP server has a `saved` tool. `saved` is missing from the root help list. "What the tool can change" omits saved searches and lists, which write to local storage. No guide page covers saved work. | Fix the help line, list `saved` at the root, add it to the state-changing list, and add a short how-to with `search ... --save-as`. |
| 10 | No | `site/src/content/docs/index.mdx:27`, `changes.mdx:29`, `site/src/data/site.json` (`counts.mcp_tools: 3`) | A hosted user is told the server has 3 tools but sees 17. | Name both: a local server starts with 3 tools; the hosted service and typed mode list one tool per entity. |
| 11 | No | `site/src/content/docs/sources/ols.mdx:16` | It says OLS is "the default disease source", but `get disease` defaults to MyDisease (reference/commands/get-disease.md:37). | Say OLS is the default for disease search only. |
| 12 | No | `crates/biomcp/typed_front_map.rs:11` (MCP instructions and help: "Article: text by PMID") | Since 1423, PMC IDs work too. The hosted instructions already say PMID/PMC/EuropePMC. | Align the wording. |
| 13 | No | `crates/biomcp/src/grammar/process_arguments.rs:44-48` | `--fields` is a public feature (features `search-fields`, `section-fields`) that help hides, so it has no reference entry and no page explains it. Several sections in one `get` is also on no page (genes-and-proteins.mdx:25 implies one section per call). | Show `--fields` in help, and add a short "Ask for less, ask for several sections" section to progressive-disclosure.mdx. |
| 14 | No | `site/src/content/docs/how-to/faers-reports.mdx:27-35` | It never says that FAERS counts include a drug in any role by default, or mentions `--drug-role suspect`. Readers may read the counts as suspect-drug counts. | Add one sentence and the flag. |
| 15 | No | sources/purple-book, who-eml, fda-withdrawn-approvals, fda-safety-signals, fda-dsc, orphadata and gencc `.mdx` (around line 31) | Each page's only example is a `biomcp --offline health` probe, so seven features have no working example. | Record one real search or get for each. |
| 16 | No | Features shown only in reference pages (appendix rows marked "ref only"), among them trial results, grant search, phenotype ancestors and set ranking, `key check`, the compact catalog, the MCP call queue and MCP skills | Readers find these only by browsing the reference. | Add one line and a link to each from its capability guide. |
| 17 | No | `biomcp help --format md` output (root help) | `&lt;id&gt;` and `sync\_timeout\_seconds` appear literally in a terminal. | Unescape for terminal Markdown. |
| 18 | No | `site/src/content/docs/getting-started/use-the-mcp.mdx:174` | It says "one of four statuses", but error replies add `usage`, `local` and `expired` (shown on troubleshooting pages). | Say "a data reply carries one of four". |
| 19 | No | `llms-full.txt` (2.6 MB) | Too large for most agent contexts. | Consider guides only in `llms-full.txt`, with the reference in a separate file. |

## Today's changes on main, against the docs line

| Change | On the site? | Accurate? | Example? |
| --- | --- | --- | --- |
| 1409 drug name resolution | No. get-drug help still says "search order" (fix 8) | No | No |
| 1410 antibody records | No (fix 8) | Not stated | No |
| 1411 PubMed synonyms | No mention needed. The widening rules (sources/openfda.mdx:63-69, faers.mdx:49-51) still hold, and a zero count with a PubMed error is now `failed`, which matches the status table. | Yes | No |
| 1414 label partial and route | No (fix 7). `route` appears only in reference/schemas/types.md | Not stated | No |
| 1415 same-question sweep and release rule | Developer-facing. On main `docs/development.md` (1424 edits it). No site page needed. | Yes | n/a |
| 1423 PMC ID lookup | how-to/find-articles.mdx:43 already says `get article` takes a PMCID | Yes | Yes (lit-get uses a PMID) |
| Partial versus complete | Partly. use-the-mcp.mdx:176-187 is right in plain words; the envelope and error-code rows are incomplete or wrong (fix 5) | Partly | No partial example |

## Hosted pages' links

The hosted pages (`src/pages/`) link `/`, `/account`, `/connect`, `/privacy`, `/support`, `/terms` and `/tools`, which are all hosted routes. `tools.html` links `/sources/`, which exists on the new site. `support.html:7` links `/get-started/troubleshooting` and is broken on the new site (fix 2). None of the hosted pages links to "Use the MCP" or the quickstart. Consider a "Documentation" link in `brand-header.html`. The connection steps on `home.html` match use-the-mcp.mdx:36-64 word for word, and the keys named on use-the-mcp.mdx:70 (NCBI, NCI, openFDA) match `src/account/render.rs:103-110`.

## Keep

- The fact system (`site.json`, `<Fact>`, README rendered and checked from the same facts).
- Generated command, schema and source pages, checked against the grammar.
- Recorded examples with `run.sh`, `ran` and exit status.
- The build's link, anchor, orphan, old-address and Markdown-alternate checks.
- `llms.txt` spine order.
- The plain-language status table in use-the-mcp.mdx.
- The "A good answer..." notes after each question on use-the-mcp.mdx.
- The privacy warning on every entry page.

## Not checked

- Install and upgrade on published 1.0 packages (PyPI, Homebrew, the installer script, the container image and `.mcpb`), because none is published.
- The hosted service and the third-party app menus (Claude, ChatGPT, Amazon Quick).
- Outside links: lychee is not installed on the build machine, and the site check covers internal links only.
- Search quality in the browser, and three tasks done from the nav in a browser. The walk was done on source and the built-file listings.
- The `.md` twins were counted, not compared with the HTML.

## Appendix: feature coverage

One row for each of the 174 features in `origin/main:sdlc/features.md`. Paths are under `site/src/content/docs/` unless they start with `docs/` or `crates/`. "Ref only" means the only example is on a generated reference or source page. Totals:
- Accurate: 133 yes, 32 partly, 6 no, 3 not applicable (internal guarantees).
- Example: 73 on a hand-written page, 54 on a reference page only, 47 none.

| Feature | Where documented | Accurate | Example |
| --- | --- | --- | --- |
| gene-identity | genes-and-proteins.mdx:21; user-guide/gene.mdx:15 | Y (alias, previous symbol, IDs, up to 20, approved symbol named) | Y (qs-get-gene) |
| id-spellings | user-guide/trial.mdx:15 (nct04303780), user-guide/article.mdx:15 (PMID:/doi:), user-guide/disease.mdx:15 (MONDO_0005105) | Y; rsID case (RS113488022) not stated anywhere | N (prose only) |
| gene-search | genes-and-proteins.mdx:21 (`--band`); reference/commands/search-gene.md:28-33 | Y; `--locus-group` only in reference | Y (qs-search-gene) |
| gene-bundle | local-data.mdx:12,18,30 | Y (stale rows while refreshing, `--fresh`) | Y (offline) |
| gene-help | first-query.mdx:81; troubleshooting/usage-errors.mdx:45-47 | Y | Y (ts-help) |
| gene-sections | genes-and-proteins.mdx:23-37; reference get-gene.md:33-50 | Partial: configurable deadline for first bundle publication not documented on a hand page | Y (gene-clingen, gene-sections, gene-expression) |
| gene-protein | reference get-gene.md:41 (`protein` section) only | Partial: alias/UniProt symbol fallback not described | ref only |
| gene-pathways | genes-and-proteins.mdx:29-31 | Y | Y (gene-sections) |
| gene-expression | genes-and-proteins.mdx:33-35 | Partial: subcellular location not mentioned | Y (gene-expression) |
| gene-civic | reference get-gene.md:42 only | Y | ref only |
| gene-clingen | genes-and-proteins.mdx:25-29 | Partial: dosage and actionability reports (adult/pediatric scores) not mentioned; example shows validity only | Y (gene-clingen) |
| gene-clinvar | reference get-gene.md:45 only | Y | ref only |
| gene-constraint | first-query.mdx:53-57; progressive-disclosure.mdx:35,75 | Y | Y (qs-section) |
| gene-oncokb | genes-and-proteins.mdx:16; first-query.mdx:49; results.mdx:49 | Y (no-key skip) | Y (qs-get-gene shows skip) |
| gene-retired | troubleshooting/usage-errors.mdx:49-55 (generic) | Y, generic only (example is `--mutation`, not a gene spelling) | Y (ts-retired) |
| article-search | how-to/find-articles.mdx:18-24; genes-and-proteins.mdx:21 (HER2 alias) | Partial: term-drop `next` steps for a short pool not documented; 1411 drug-synonym fix needs no doc change | Y (lit-search) |
| article-filters | how-to/find-articles.mdx:24 (`--since`, `--type`); reference search-article.md:28-49 (`--author`, `--journal`) | Partial: electronic publication date field not described | Y (lit-search, no filter shown) |
| article-fold | how-to/find-articles.mdx:28-37 | Y | Y (grammar-source, single source) |
| article-litvar | how-to/find-articles.mdx:34 | Y | N |
| article-get | how-to/find-articles.mdx:43-47; user-guide/article.mdx:15 | Y on main (1423 PMCID fallback matches "takes a PMID, a PMCID or a DOI"); retraction links and Bookshelf chapters not mentioned | Y (lit-get) |
| article-sections | how-to/find-articles.mdx:47 | Y | N (named only) |
| article-citations | how-to/find-articles/citations.mdx:11-29 | Partial: `--sort citations` at find-articles.mdx:24; explicit missing counts not described | Y (lit-citations) |
| article-fulltext | how-to/find-articles/read-full-text.mdx | Y | Y (lit-fulltext, lit-text-find) |
| article-retired | troubleshooting/usage-errors.mdx:49 (generic) | Y, generic | Y (ts-retired, generic) |
| mcp-parity | reference/mcp-server.md:92-98; getting-started/mcp-clients.mdx:41 | Y (18 typed tools) | ref only (mcp-call shows single tool) |
| schema-discovery | getting-started/installation.mdx:69; results.mdx:27; reference/commands/schema.md | Y | ref only |
| corporate-network | getting-started/api-keys/config-file.mdx:3-39; troubleshooting/local-failure.mdx:30 | Y | Y (ts-no-proxy) |
| mcp-typed-discovery | reference/mcp-server.md:100-108 only | Y | ref only (no hand-written page names `--catalog compact`) |
| markdown-view | first-query.mdx:35-63 | Y | Y (qs-search-gene, key-list) |
| article-semantic-sections | how-to/find-articles.mdx:47 (`tldr`); citations.mdx:28 | Partial: citation edges with contexts only listed in a table | N |
| source-controls | config-file.mdx:28 (`disable_sources`); results.mdx:53; sources pages | Y | Y (disable-sources example exists) |
| article-named-search | how-to/find-articles.mdx:36-37 (litsense, pubtator) | Y | N |
| article-supplements | how-to/find-articles/supplements.mdx | Y | Y (lit-supplements, lit-supplement-find) |
| article-preprints | reference get-article.md:53 (`PPR1295425 fulltext`) only | Partial: get-article input text "PubMed, PMC or DOI IDs" (get-article.md:29) omits Europe PMC preprint IDs | ref only |
| article-help | first-query.mdx:81 (generic help) | Y | ref only |
| mcp-http | getting-started/remote-http.mdx:29-59 | Y | Y (server-mcp-http, server-health) |
| mcp-call-queue | reference/settings.md:34-35 only | Partial: no page explains the queue or the wait refusal | N |
| article-evidence | how-to/find-articles/citations.mdx:28,35 | Y | N |
| article-recommendations | how-to/find-articles/citations.mdx:29 | Y | N |
| article-saves | how-to/find-articles/save-files.mdx | Y | Y (lit-save-rules) |
| article-pdf | how-to/find-articles/save-files.mdx:11; find-articles.mdx:47 | Y | Partial (save rules example; no `article pdf` link listing) |
| key-registration | getting-started/api-keys.mdx:26-42 | Y | Y (key-list, key-set-demo) |
| source-key-check | reference/commands/key-check.md only | Y; api-keys.mdx never names `key check`; hosted per-request check not described | ref only |
| variant-identity | how-to/annotate-variants.mdx:18-28 (rsID, CAid, ClinVar ID, HGVS, `--build`); sources/myvariant.mdx:47-61 | Y | Y (variant-search, `get variant 'chr7:g...' --build GRCh38`) |
| clinvar-archive-accession | reference/commands/get-variant.md:35,47 (`--clinvar-kind`, RCV/SCV input); variant-assertions.md:30,34 (`--version`) | partial: archive-holding and row marking not explained on any hand-written page | ref only |
| search-fields | reference/use-cases.md:31; sources/drugsfda.mdx:99; schemas/types.md:22 | partial: `--fields` is hidden from CLI help (process_arguments.rs on main) and no page explains it, its refusals or MCP `fields` list | N (only incidental uses) |
| section-fields | same as search-fields (use-cases.md:31 uses it on `get trial ... locations`) | partial: no explanation anywhere | N |
| trial-search-matched-arms | reference/commands/search-trial.md:30 (`--arms-for`) | Y (ref) | ref only |
| trial-search | how-to/find-trials.mdx:18-32 (filters, count-only, paging); search-trial.md:36,41,53,57 (country, facility/sponsor broadening, PHASE3) | Y; fallback, condition-mismatch and gene-context notices not described on hand-written pages | Y |
| trial-get | how-to/find-trials.mdx:34-46 (card, eligibility continuation); get-trial.md | Y; stop reason and enrollment not mentioned | Y |
| trial-nci | how-to/find-trials.mdx:56-62; sources/nci.mdx:30,54-58 (facility exact name, biomarker concepts) | Y | Y (nokey run only; keyed run ref only) |
| trial-publications | get-trial.md:55-56,72; trial-document.md:26-27; find-trials.mdx:54 (`trial document --save`) | Y | ref only (`get trial NCT04303780 documents`) |
| trial-sites | find-trials.mdx:48-52 (locations); get-trial.md:29,37,53 (`--state`, radius, missing coordinates) | Y | Y (trial-locations); state/radius ref only |
| variant-population | how-to/annotate-variants.mdx:38-44; how-to/gnomad-frequency.mdx; sources/gnomad.mdx:42-50; get-variant.md:58 (out of scope classes) | Y | Y |
| variant-search | annotate-variants.mdx:18-22; sources/myvariant.mdx:47-61 (GRCh38 default, raw query, build) | Y; SnpEff corroboration and ClinVar-by-gene listing not on hand-written pages | Y |
| trial-help | reference/commands/help-search-trial.md, help-trial*.md (generated) | Y | ref only |
| variant-recurrence | annotate-variants.mdx:64; studies-and-cell-lines.mdx:57 | Y | N (syntax only, no runnable values) |
| variant-normalization | annotate-variants.mdx:30-36 | Y | Y (variant-normalize) |
| variant-assertions | annotate-variants.mdx:46-52; use-cases.md:18 | Y | Y (variant-clinvar) |
| variant-civic | annotate-variants.mdx:54-58 (`membership`); get-variant.md:47 (profile ID or exact name with civic) | partial: name matching, prefix suggestions and profile-number refusal undocumented | Y (variant-civic) |
| variant-hotspots | get-variant.md:48 (section list); sources/hotspots.mdx | Y (thin) | src page example only |
| variant-oncokb | get-variant.md:46,62 (`--tumor-type`); troubleshooting.mdx:32-34 (no-key) | Y | src page (nokey) only |
| variant-help | reference/commands/help-variant*.md (generated) | Y | ref only |
| drug-native-sources | drugs-and-safety.mdx:27-31 (targets); sources/chembl.mdx:62-64 (drug names); sources/opentargets.mdx:40 | partial: "all ChEMBL forms with source molecule" and alias retry not described | Y (drug-targets) |
| drug-ema | user-guide/drug.mdx:29; sources/ema.mdx:16,42; upgrade-from-0-9.mdx:28,44 | partial: name widening for EMA is on docs/cautions.md, not on site ema page; ema.mdx:42 says reads only the last sync, omits live first fetch (stated in drug.mdx:29) | src page example; use-cases.md:19 ref |
| drug-civic | get-drug.md:28-30,35-37 (civic options); sources/civic.mdx:16 | Y (ref only); "get with no section reads civic" undocumented | ref only |
| drug-mychem | drugs-and-safety.mdx:21-25 (default source, Keytruda brand to pembrolizumab) | partial: GtoPdb digit-key (antibody) records and ChEMBL ID read via MyChem not documented | Y (drug-search, by vemurafenib) |
| drug-label | drugs-and-safety/labels.mdx:17-23 (search, widening, `--exact-term`); sources/openfda.mdx:55-67 | partial: 1414 behaviour missing: a label lacking the asked section now returns `partial` with a count of other labels that carry it and offers them (label_elsewhere.rs on main); brand prefix match (WELLBUTRIN XL) and generic fallback undocumented; `route` only in schemas/types.md | Y (drug-label, drug-label-text, by set ID only) |
| drug-label-mechanism | search-drug.md:41 (`--mechanism-of-action`); sources/openfda.mdx:61 (matched_sentence, `--application-type`) | Y | ref only |
| several-sections | nowhere on site hand-written pages; release/notes.md:301 in repo | N (undocumented on site; genes-and-proteins.mdx:25 says "Each section reads one source" and shows one section per call) | N |
| drug-approvals | drugs-and-safety.mdx:33-39; sources/drugsfda.mdx:45-56,89-105; search-drug.md:28 (`--applicant`) | Y | Y (drug-fda) |
| drug-label-history | sources/drugsfda.mdx:57-88; get-drug.md:88-91 | Y | ref only |
| drug-markets | get-drug.md:63,81; sources/drugsfda.mdx:97 | Y (thin) | ref only (`get drug dolutegravir markets`) |
| disease-ols | diseases-and-phenotypes.mdx:20-22; sources/ols.mdx:16,42,48 (`target_url`) | partial: obsolete record `partial` + replacement undocumented; ols.mdx:16 calls OLS "the default disease source" while get-disease.md:37 says get defaults to MyDisease | Y (disease-search) |
| disease-hpo-release | sources/hpo.mdx:40 only | N: release pinning and IEA inclusion undocumented | N |
| disease-mydisease | diseases-and-phenotypes.mdx:26-28; sources/mydisease.mdx:46 (DOID/OMIM/ORPHA via MONDO xref) | partial: obsolete-record partial undocumented | Y (disease-get) |
| disease-seer | diseases-and-phenotypes.mdx:52-58; sources/seer.mdx:47-49 | Y | Y (seer-sites); survival/incidence syntax only |
| disease-orphadata | sources/orphadata.mdx:60-66 | Y | N (page example is a `health` registry probe) |
| drug-purple-book | sources/purple-book.mdx; search-drug.md:33 (`--device`); sync.md:27 (`--file`) | Y (source page) | N (page example is a `health` probe) |
| drug-who-eml | get-drug.md:64; sources/who-eml.mdx:62 | Y | N (health probe only) |
| drug-fda-withdrawn-approvals | search-drug.md:54; sources/fda-withdrawn-approvals.mdx | Y | N (health probe only) |
| drug-fda-safety-signals | search-drug.md:54; sources/fda-safety-signals.mdx | Y | N (health probe only) |
| drug-fda-dsc | get-drug.md:45 (UUID); sources/fda-dsc.mdx | Y | N (health probe only) |
| drug-ddinter | drugs-and-safety/interactions.mdx:11-24; sources/ddinter.mdx:16,25 | Y | Y (drug-interactions) |
| disease-monarch | diseases-and-phenotypes.mdx:32-38; sources/monarch-initiative.mdx:48 | partial: obsolete-disease partial with replacement undocumented | Y (disease-genes) |
| disease-gene-validity | get-disease.md:28,37-38,57; sources/clingen.mdx, sources/gencc.mdx:70 | Y (ref); MONDO descendants and OMIM/Orphanet routing not on hand-written pages | ref only (gencc page example is a health probe) |
| drug-next-steps | not found (only get-variant.md:46 `--tumor-type`) | N: drug-claim to OncoKB next steps undocumented | N |
| drug-retirements | upgrade-from-0-9.mdx:54-56; reference/upgrade-map.md:76-82 | Y | Y (ts-retired) |
| drug-failures | results.mdx:43-53 (source states, generic) | Y (generic) | N |
| drug-identity | not described | N (internal guarantee; no page says joins are rejected) | N |
| drug-help | reference/commands/help-get-drug.md, help-search-drug.md, help-drug.md (generated) | Y | ref only |
| diagnostic-gtr | how-to/companion-diagnostics.mdx:47-61; user-guide/diagnostic.mdx:15,29; sources/gtr.mdx | Y. Versionless GTR accession (resolves to current, offers last version) is not stated on any hand page | Y (task-cdx-gtr) |
| adverse-event-search | drugs-and-safety/adverse-events.mdx:11-33; how-to/faers-reports.mdx:20-41 | Partial. Name widening and --exact-term are stated (faers-reports.mdx:35), but no hand page says FAERS counts reports in any drug role by default or names `--drug-role suspect`; date filter given as YYYY-MM-DD only though YYYY-MM and YYYY are accepted | Y (ae-search, task-faers-counts) |
| cpic-pgx | how-to/pgx-guidelines.mdx (pairs, guidelines, diplotype); user-guide/pgx.mdx:15 | Y. The retry of a drug name with no pair (5-FU, a brand) under the drug's other names is not mentioned | Y (task-pgx-pairs, task-pgx-guidelines, task-pgx-diplotype) |
| maude-reports | drugs-and-safety/adverse-events.mdx:30; sources/maude.mdx; reference/commands/search-adverse-event.md | Y, one table row only; product-code, problem-phrase and event-type filters only in the reference | source page (src-maude) |
| adverse-event-get | drugs-and-safety/adverse-events.mdx:23; how-to/faers-reports.mdx:45; reference/commands/get-adverse-event.md | Y | ref only (task-faers-report prints IDs only) |
| diagnostic-cdx | how-to/companion-diagnostics.mdx:19-45,61; user-guide/diagnostic.mdx:29 | Y. `--regimen-partner` and the `auto_sync_max_bytes` ceiling only in the reference | Y (task-cdx-search, task-cdx-cells, diagnostic-cdx) |
| adverse-event-retirements | upgrade-from-0-9.mdx:54-58; troubleshooting/usage-errors.mdx:49; reference/upgrade-map.md:17-19 | Y | Y (ts-retired, generic) |
| adverse-event-failures | troubleshooting.mdx:36-56; results.mdx | Y (generic failed/partial states) | N |
| clinpgx-annotations | user-guide/pgx.mdx:15; drugs-and-safety.mdx:48; sources/pharmgkb.mdx | Partial. User guide says annotations "for a gene"; lookup by variant or drug and the evidence-level filter appear only in the reference and the upgrade map (reference/upgrade-map.md:99). Nav label says ClinPGx, but the source page is named pharmgkb | source page (src-clinpgx) |
| diagnostic-who | user-guide/diagnostic.mdx:15,29; local-data.mdx; sources/who-ivd.mdx | Y | source page (src-who-ivd) |
| diagnostic-pma | user-guide/diagnostic.mdx:15; sources/fda-pma.mdx; reference/commands/get-diagnostic.md | Y, one clause on hand pages | source page (src-fda-pma) |
| pgx-retirements | reference/upgrade-map.md:99-100; troubleshooting/usage-errors.mdx:49 | Y | ref only |
| diagnostic-510k | user-guide/diagnostic.mdx:15; sources/fda-510k.mdx | Y. The De Novo (DENG) label is not mentioned | source page (src-fda-510k) |
| diagnostic-retirements | reference/upgrade-map.md:69-70 | Y | ref only |
| drug-who-medicines | drugs-and-safety.mdx:17; user-guide/drug.mdx:29; sources/who-prequalification.mdx | Y. Date-range filters and newest-first order only in the reference | source page (src-who-pq) |
| vaers-summary | drugs-and-safety/adverse-events.mdx:31-33; sources/vaers.mdx | Y | source page (src-vaers) |
| diagnostic-who-search | reference/commands/search-diagnostic.md:49-54 (--marker, --manufacturer, --prequalified-from/to); how-to/companion-diagnostics.mdx:67 points to `--source who-ivd` | Y | ref only |
| mcp-research | getting-started/mcp-clients/chatgpt.mdx:11-34; reference/mcp-server.md:86; upgrade-from-0-9.mdx:79 | Y | Y (mcp-search-tool) |
| mcp-skills | reference/mcp-server.md:112 (generated); reference/settings.md:37 | Partial. No hand page says the server itself serves the skill over MCP (skill:// resources, Skills over MCP); getting-started/mcp-clients/agent-skill.mdx covers only the shell `skill install` route | N (no MCP-side example) |
| store-clean | local-data.mdx:44-50; getting-started/mcp-clients/what-the-tool-can-change.mdx:16; concepts/glossary.md:32 | Y. The damaged-cache path-and-remedy message is not covered, and nothing says saved work survives a clean | Y (store-clean) |
| saved-work | changes.mdx:19 (one line); getting-started/mcp-clients.mdx:41; reference/commands/saved*.md (generated); reference/mcp-server.md:92 | N/partial. No hand-written page and no mention of `--save-as` in any guide. Generated saved.md (from crates/biomcp/src/saved_help.rs:123) says "command line only", but the typed MCP `saved` tool exists (reference/mcp-server.md:92; crates/biomcp/src/mcp/typed/saved.rs). `saved` is missing from root `biomcp --help` (docs/reference/commands.md root list); it is reached only through crate::saved::grammar. what-the-tool-can-change.mdx:12-18 does not list saved as a local write | ref only |
| study-catalog | studies-and-cell-lines.mdx:49-55; user-guide/study.mdx:15 | Y | Y (study-search, study-search-synced) |
| study-get | studies-and-cell-lines.mdx:57; reference/commands/get-study.md:35-48 | Y | ref only |
| study-rows | reference/commands/get-study.md:43-45 only | Y in the reference. No hand page names mutations or samples, or the approved-symbol retry for braf or an alias | ref only |
| study-structural-variants | reference/commands/get-study.md:44 only | Y | ref only (no SV example in the reference either) |
| study-copy-number | reference/commands/get-study.md:46 | Y | ref only (get-study.md:53) |
| gwas-search | diseases-and-phenotypes.mdx:60-70; user-guide/gwas.mdx | Y | Y (gwas-variant) |
| protein-search | genes-and-proteins.mdx:40 (`search protein BRAF`) | Y | ref only |
| protein-identity | genes-and-proteins.mdx:40-43; user-guide/protein.mdx | Partial. Says get protein "takes a UniProt accession", but it also takes gene symbols and up to 20 inputs (reference/commands/get-protein.md:30,56). The UniProt merge follow is not mentioned | Y (protein-get) |
| phenotype-identity | diseases-and-phenotypes.mdx:40-50; user-guide/phenotype.mdx:15 | Y. Says `search phenotype` "finds HPO terms"; the search runs on Monarch (search-phenotype.md:33). Wording is acceptable | Y (phenotype-search) |
| pathway-reactome | genes-and-proteins.mdx:47-60; user-guide/pathway.mdx | Y | Y (pathway-search) |
| pathway-wikipathways | genes-and-proteins.mdx:55-57; sources/wikipathways.mdx | Y | Y (pathway-wikipathways) |
| study-files | reference/commands/get-study.md:47; reference/upgrade-map.md:106 | Y | ref only |
| phenotype-sections | diseases-and-phenotypes.mdx:50 (link only); reference/commands/get-phenotype.md:42-44 | Y | ref only |
| phenotype-ancestors | reference/commands/get-phenotype.md:32,47 only | Y. Undocumented on hand pages, though it is the feature's main question ("is term A under term B") | N (the reference has no ancestors example) |
| pathway-wikipathways-genes | genes-and-proteins.mdx:51 (Reactome example); reference/commands/pathway-genes.md | Y. The unmapped-node disclosure is not explained | Y (pathway-genes, Reactome) |
| phenotype-associations | diseases-and-phenotypes.mdx:46-50 | Y | Y (phenotype-genes) |
| phenotype-set-ranking | reference/commands/search-phenotype.md:28-34,43 only | Y. No hand page; a strong clinical use (rank genes for a set of HPO terms) stays hidden | ref only |
| gwas-get | diseases-and-phenotypes.mdx:66; user-guide/gwas.mdx:21-23 | Y. Unpublished-study cards are not mentioned | ref only |
| pathway-retirements | reference/upgrade-map.md:90-97 | Y | ref only |
| pathway-failures | troubleshooting.mdx:36-56 (generic) | Y | N |
| study-retirements | reference/upgrade-map.md:105-113 | Y | ref only |
| study-failures | troubleshooting.mdx (generic) | Y | N |
| protein-sections | reference/commands/get-protein.md:38-47; protein-*.md relation pages; concepts/progressive-disclosure.mdx:41 | Y | ref only (grammar-relation example on concepts page for domains) |
| protein-chembl | reference/commands/get-protein.md:43 only | Y | ref only |
| protein-domains-complexes | user-guide/protein.mdx:15; genes-and-proteins.mdx:45; concepts/progressive-disclosure.mdx:41; sources/complex-portal.mdx | Y | Y (grammar-page and grammar-relation on InterPro; complexes on the source page only) |
| protein-string | reference/commands/get-protein.md:42 only | Y. No hand page mentions STRING interactions; changes.mdx:23 lists the protein relations but not interactions | ref only |
| pathway-help | reference/commands/help-pathway*.md; user-guide/pathway.mdx | Y | ref only |
| protein-docs-accounting | reference/commands/protein*.md, help-protein*.md | Y | ref only |
| cell-line-identity | studies-and-cell-lines.mdx:21-37; user-guide/cell-line.mdx; sources/cellosaurus.mdx | Y | Y |
| cell-line-chembl | studies-and-cell-lines.mdx:39-45 (chembl section + assay-count) | Y | Y |
| cell-line-sections | studies-and-cell-lines.mdx:37,61 (variants); sources/cellosaurus.mdx:16 | Y (names/identity/xrefs only listed, not shown) | Y (variants only) |
| cell-line-all | reference/commands/get-cell-line.md (`all` section) | Y | ref only |
| author-search | user-guide/author.mdx; sources/pubmed.mdx:36, sources/semantic-scholar.mdx:36; reference/commands/search-author.md | Y | ref only |
| author-orcid | user-guide/author.mdx:15; sources/orcid.mdx:36-37 | Y | ref only |
| author-papers | sources/orcid.mdx:36; reference/commands/author-papers.md | Y | ref only |
| cache-resilience | not documented (internal robustness; reasonable to omit) | n/a | N |
| housekeeping | getting-started/installation.mdx; troubleshooting.mdx:20; upgrade-from-0-9.mdx:67-68 (`version`, `mcp-config`) | Y | Y |
| store-coexistence | not documented (no page mentions bundle generations or import between them) | n/a | N |
| agent-skill | getting-started/mcp-clients/agent-skill.mdx; upgrade-from-0-9.mdx:73 | Y | Y |
| variant-alphagenome | sources/alphagenome.mdx; troubleshooting.mdx:32-34; getting-started/api-keys.mdx:48 | Y | ref only (keyed source; no runnable page example) |
| query-validation | troubleshooting/usage-errors.mdx; reference/commands/* ("Listed choices accept any letter case") | Y | Y |
| cli-errors | getting-started/first-query.mdx:77; getting-started/remote-http.mdx:51 (JSON on stdout, message on stderr) | partial: the `--format md` rule (Markdown error to stderr, same exit code) is not stated anywhere | Y |
| local-file-persistence | not documented (private cache file mode, symlinked config kept) | n/a | N |
| diagnostic-device-recall | user-guide/diagnostic.mdx:15 (one clause); sources/fda-device-recall.mdx:72-76; reference/commands/search-diagnostic.md:32-45 | Y | ref only |
| grant-search | reference/entities.md:33; reference/commands/search-grant.md; sources/nih-reporter.mdx | Y | ref only (no hand-written page or user-guide entry for grant) |
| organization-nci | user-guide/organization.mdx:14-24; sources/nci.mdx:52 | Y | Y (needs NCI key) |
| biomarker-nci | user-guide/biomarker.mdx:14 | Y | ref only |
| drug-recall | reference/commands/search-drug.md:34 (widening list); sources/fda-drug-recall.mdx (example is a `health` call, not a recall search) | partial: the Glucophage/metformin salt-molecule rule is stated only for labels (sources/openfda.mdx:67), not for recalls | N (source page example is `biomcp --offline health`) |
| variant-clinvar-haplotype | reference/schemas/types.md only | Y | N |
| mcp-hosted | getting-started/mcp-clients/what-the-tool-can-change.mdx:26; getting-started/remote-http.mdx:61-63; getting-started/use-the-mcp.mdx:24-71; reference/mcp-server.md | Y | Y (refusal example) |
| source-pacing | reference/settings.md; reference/global-options.md (docs/reference/source-pacing.md is not a site page) | Y | N |
| device-approval-search | user-guide/diagnostic.mdx:15; sources/fda-pma.mdx, sources/fda-510k.mdx; reference/commands/search-diagnostic.md | Y | ref only |
| fda-document-text | reference/commands/get-diagnostic.md:48 (`summary` SSED); sources/drugsfda.mdx:51-55 | Y | ref only |
| drug-name-get | reference/commands/get-drug.md:45 (salt/ester list); drugs-and-safety.mdx:25 (brand→ingredient only); sources/chembl.mdx:64 | N: (1) get-drug.md:45 and main's help text say "Others use search order", but MyChem now ranks own name before salt/synonym (1409, crates/biomcp-query/src/drug/name_pages/mychem.rs:235-256); (2) the ChEMBL identity fallback when MyChem fails, and its `partial` status (1410, crates/biomcp-query/src/drug/aliases/named_get.rs:63-67,138), are on no page, and concepts/progressive-disclosure.mdx:13 says "every source is chosen by you, never by a fallback"; (3) generic-name label choice (brand holder, original packager, most indications), `partial` when other labels carry the asked section, brand prefix match/ingredient fallback, and label routes (1414) are on no page: drugs-and-safety/labels.mdx covers only a set-ID read | N for these behaviours (labels.mdx example reads by set ID only) |
| trial-results | reference/commands/get-trial.md:35-57 (`results`, `flow`, `baseline`) | Y | ref only (user-guide/trial.mdx and how-to/find-trials.mdx never show results) |
| bundle-sync-time-limit | reference/settings.md:51; reference/commands/sync.md:13 | Y | ref only |
| sync-local-failure-names-cause | troubleshooting/local-failure.mdx:11-15; reference/error-codes.md (exit 5) | partial: `local_error` field not named | N |
| source-data-age | reference/settings.md:49 (`source_data_max_age_days`); local-data.mdx:30 (stale, hosted retrieval date); reference/envelope.md:31 | partial: copy origin/acquired receipt (live/cache/bundled/archive) explained nowhere outside schemas | N |
| drug-name-search | sources/openfda.mdx:63-69 (labels); sources/faers.mdx:49-51; how-to/faers-reports.mdx; reference/commands/search-drug.md:34, search-article.md:31-32, search-trial.md:40 | partial: article and trial widening (PubMed, Europe PMC, ClinicalTrials.gov), Drugs@FDA and EMA widening are only one-line reference entries; 1411 (names with PubMed syntax such as "Hc #1" quoted, a zero count with a PubMed error is `failed`, not `complete`) is on no page | ref only (labels/FAERS: Y) |
| search-paging | concepts/progressive-disclosure.mdx:61-65; how-to/find-trials.mdx:32; how-to/pgx-guidelines.mdx:28 | Y | Y |
| runnable-related-queries | concepts/progressive-disclosure.mdx:47-55; results.mdx:33; reference/envelope.md (`kind`) | partial: fill-in option templates (`options` with placeholders such as `<YYYY-MM-DD>`) are described only in docs/reference/mcp-tools.md, not on a site page | Y |
| list-paging | concepts/progressive-disclosure.mdx:61-65; concepts/glossary.md:36 (pool); diseases-and-phenotypes.mdx:38; how-to/gnomad-frequency.mdx:41 | partial: 200-row/100-row ceilings and "page past the end is empty with its total" stated only in reference option tables | Y |
