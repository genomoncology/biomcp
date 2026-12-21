# BioMCP core docs review before 1.0

## Grade

**D (57 percent, 17 of 30), provisional.** No cap applied: no dimension scored 0, and every install and quickstart step on main ran. The grade is provisional because the site sample (13 hand-written pages plus examples) is below the 20 percent minimum of a 528-page site, most of which is generated reference.

The grade scores what ships from main today: the README, `docs/`, the help text and the skill. The docs site is not on main. It sits on `origin/ticket/0401-refresh-docs-site`, which ticket 0401 lands in the release session. If that branch is refreshed against the release commit and lands, the projected score is about 26 of 30 (87 percent, B). The site is the strongest part of the docs system and the main reason the gap is so large.

## Snapshot

- Main reviewed: `7d057d9f0af0712e11b65436b20e892244ca4e7d` (2026-12-02 14:17 -0500). Rechecked at the end of the review; main had not moved.
- Site sources: `origin/ticket/0401-refresh-docs-site` at `6f75325f9` (2026-11-10). It is 831 main commits behind and 59 commits ahead. `origin/docs/site` (`edbd9f7ae`, 2026-10-28) is older still.
- Binary: the 1.0 candidate build, reporting `biomcp 1.0.0`, commit `f7ac21c53`. That is 4 commits behind the main reviewed. Most runs used a temporary HOME and config folder, with no keys.
- Live biomcp.org still serves the 0.9 mkdocs site and its 0.9 `llms.txt`. This is expected before the cut.
- Date: 2026-12-02.
- Pages read on main, all in full or nearly: `README.md`, `CHANGELOG.md`, `AGENTS.md`, `docs/configuration.md`, `docs/recipes.md`, `docs/cautions.md` (first part), `docs/reference/commands.md` (structure, plus the gene and trial sections), `release/notes.md` (first part), `sdlc/planning/upgrade.md` (first part), `skills/SKILL.md`, and `skills/use-cases/` (listing).
- Site pages read on the 0401 branch: `index`, `getting-started/first-query`, `getting-started/mcp-clients`, `answers/trials-near-location`, `site/README.md`, `product.config.mjs` (nav and spine), `site.json`, and `reference/mcp-server.md` (typed-tool section). From front matter only, for page kind and size: `how-to/find-trials`, `user-guide/gene`, `results`, `upgrade-from-0-9`, `troubleshooting`, `getting-started/installation`, `concepts/progressive-disclosure`, `local-data`, `sources/index` and `drugs-and-safety`.

## Dimension scores

| Dimension | Score | Evidence |
| --- | --- | --- |
| First success | 2 | README line 7 gives one install command. The first runnable example, `biomcp get gene KRAS`, comes only after the keys and network sections (about line 27), and no README example shows its output. All three README examples ran with exit 0. |
| Truth | 2 | Every README claim I checked holds on the binary: `help key oncokb`, `help network ca_bundle`, `help network proxy`, `key check`, `article text 28944238`, `search trial --gene BRAF --variant V600E`, `mcp-config`, and all six README anchors. The waiting site branch is wrong in places (see fix 1). |
| Examples | 2 | `make docs-check` runs the README cases against recordings (`cargo test ... readme/`). But `docs/recipes.md` holds 4 commands and no output, and the README shows no output. The site has about 60 gated examples with saved output, but it is not on main. |
| One goal per page | 1 | The README is mostly reference: about 15 paragraphs on keys, proxies, drug-name expansion, trial variant spellings, bundle sync, and HTTP refusals. `docs/cautions.md` opens with "Cache and store storage". `docs/configuration.md` mixes a how-to (local source exclusions), reference (keys table) and explanation (MCP tool design). The site separates kinds well: 38 how-to, 4 tutorial, 3 explanation and 457 reference pages, each with `kind:` front matter. |
| Findability | 1 | Main has no nav. The README never links to biomcp.org. `docs/reference/commands.md` is one 13,114-line file. `docs/development.md` is linked only from CONTRIBUTING. Help output contains no URL or docs pointer (0 matches for `biomcp.org` or `http` in `help`, `help gene`, `help trial`, `help search`, `help serve` and `help key`). |
| Reference completeness | 3 | `commands.md` is generated from the grammar (`make docs-generate`), and `grammar::reference::reference_matches_grammar` checks it in docs-check. It has 246 command sections with types, defaults, choices and examples. The skill lists the exit codes and error codes. |
| Surface parity | 2 | The help worked examples pair each CLI call with its typed MCP call. `docs/configuration.md#mcp-tools` lists every typed tool, its actions and an example. Recipes run through both the CLI and MCP. The MCP reference is a section of the configuration page, not a page shaped like the CLI reference. |
| Clarity | 1 | README paragraphs run 6 to 9 sentences and use terms they never define: "source notices", "pool", "replay", "read budget", "bundle". The upgrade guide speaks in planning terms: "decided leaf commands ... from the parity ledger's slice accounting", with "Migration ruling" links into `slices/*.md`. SKILL.md is telegraphic, for example "PGx, biomarker, organization and diagnostic search by flags." |
| Agent readiness | 1 | Main has no `llms.txt`. Help is JSON by default, and `biomcp skill` prints guidance with no network calls. The site branch generates `llms.txt` in the llmstxt.org shape, `llms-full.txt`, a Markdown twin for every page and Pagefind search. It has no `rel="alternate" type="text/markdown"` link and no copy-as-Markdown control. That would score 2 once it lands. |
| Upkeep | 2 | The landing gate's full stage runs `docs-check`, which covers the README cases, the reference, and the release docs tests. The site build checks links, orphans, examples and the README facts, but only on its branch, which has fallen 831 commits behind. CHANGELOG is one paragraph. The upgrade page lives under `sdlc/planning/`. |

## Top fixes, ranked by reader harm

1. **Blocking 1.0. Refresh the site against the release commit and land it, as ticket 0401 plans.** Readers misled: until it lands, 1.0 users who go to biomcp.org get 0.9 docs and the 0.9 `llms.txt`. The branch as it stands is also wrong against main:
   - `site.json` says `typed_mcp_tools: 17`, and `reference/mcp-server.md:64` says "exposes 17 tools". Main has 18; `saved` is missing.
   - `getting-started/mcp-clients.mdx:16` shows `{"get":{"input":["BRAF"]}}`, but the README and the configuration page say every get takes `id`.
   - `answers/trials-near-location.mdx` says a negative `--lon -74.0060` without `=` stops with `usage.arguments`. On the binary it returns 70 trials with exit 0.
   - The saved quickstart error example shows `biomcp.error/4` and an older message. The binary returns `biomcp.error/5`, and the `qs-next` section list has changed. The `exact` check catches these on rebuild, but the pages around them need review.

   Smallest change: run 0401 on the release commit, then `npm run examples` and `npm run build`, and fix the hand-written pages the build cannot see.
2. **Blocking 1.0. Give 0.9 users an upgrade page written for readers.** Readers stuck: the README (line 9), CHANGELOG and release notes all send 0.9 users to `sdlc/planning/upgrade.md`, a planning record that speaks of rulings, slices and the parity ledger. Smallest change: point all three at the site's `upgrade-from-0-9` page once it lands, or at a reader-facing `docs/upgrade.md` with old command, new command and reason. Keep the ledger as its source.
3. **Polish. Put a first success on the README's first screen.** Readers slowed: move "Ask a question", with one short sample of output, directly under install. Add a link to biomcp.org. Move the paragraphs on drug-name expansion, trial variant spellings and bundle sync to `docs/cautions.md` or the site, which already cover them.
4. **Polish. Make help point to the docs and fix three small help gaps.**
   - No help output names a docs page.
   - `biomcp --help --format md` ignores `--format` and prints JSON, while `biomcp help --format md` prints Markdown.
   - The `biomcp source` entry says "List source names as JSON", but bare `biomcp source` is a usage error; it needs `biomcp source list`.
   - `help gene` ends with the filler line "Describe help gene."
5. **Polish. Strengthen the skill's trigger and wording.** The SKILL.md description, "Read biomedical records.", is too thin for an agent to know when to load it. The body is telegraphic and never points to the 18 `skills/use-cases/` files. Smallest change: a one-sentence description that names genes, variants, trials, drugs and articles, and one line linking the use cases.
6. **Polish. Split the main docs by kind.** `docs/cautions.md` and `docs/configuration.md` mix kinds. Once the site lands, consider making `docs/` point to it so each fact lives in one place.
7. **Polish. Agent extras on the site.** Add `rel="alternate" type="text/markdown"` in `Head.astro` and a copy-as-Markdown control. Mention `/llms.txt` in the README.

Slop findings (repeated paragraphs between the README and `cautions.md`, and the "this command reference" wording in the README) go to deslop-docs verdicts.

## Keep

- The generated command reference and its grammar test.
- README cases executed against recordings in `make docs-check`.
- The help worked examples that pair each CLI call with its typed MCP call.
- On the site branch:
  - page briefs in front matter (`goal`, `reader`, `kind`, `verified`);
  - `site.json` as the single home of shared facts, with a check that prose never types the version;
  - gated examples with saved output and `exact` byte comparison;
  - Markdown twins, `llms.txt` and `llms-full.txt` that fail the build on a raw component tag;
  - a quickstart that teaches two common failures.

## Not checked

- I did not build the site or run `make docs-check` (no `pm job`). The site build's link, orphan and example checks are untested on current main.
- No published 1.0 package exists, so I did not walk the install. `uv tool install biomcp-cli` installs 0.9.3 until publication.
- lychee, jscpd and markdownlint are not installed on this machine, so the deslop scanners did not run.
- Site pages beyond the sample above. The 457 generated reference pages were not read.
- I ran about 25 commands taken from the README, the skill and the site. All returned exit 0, or the exit their page states, except the negative-longitude claim in fix 1. Live replies can differ from the saved output.
- Side effect: one run of the 1.0 binary used the real HOME. It printed "cleared outdated biomcp-fetch cache tables; they will be rebuilt as needed", so the local BioMCP cache folder (the user cache folder) was upgraded in place. The 1.0 binary does this on first use, and the tables rebuild as needed.
