# 1625 — New homepage and one page for connecting an app

Status: COMPLETE.
Landed: f59f3951e455c988cb2329a5e45f3515566e6333

Depends on: 1624
Depends on: 1637

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

Connect your AI app, Claude Desktop, Install and Quickstart say what the approved rewrites say, in one consistent look, and nothing needed is left only on a page 1626 will remove.

## Decisions

- Use the approved text in the hosting repository's `sdlc/data/simpler-site/` (`homepage.md`, `use-the-mcp.md`, `claude-desktop.md`, `install.md`, `quickstart.md`, and the picture `homepage-mockup-ipad.png`). Keep the page addresses; save as `.mdx`.
- Ian, 2026-12-21: no downloads on the homepage; "Just tell them generic steps that will not go out of date. And the focus for Claude Desktop should be remote MCP."
- PM decision 2026-12-21: `site/src/styles/components.css` holds the one set of shared styles: header, button, address box with copy, notice, table. Hosted pages use an exact copy (hosting 0187), so it depends on nothing in Starlight. `brand.css` keeps only Starlight settings.
- The homepage is 1637. Its browser title still reads "BioMCP | BioMCP", so this ticket also gives the homepage its title from `titles.csv`, with nothing added after it.
- Connect an agent becomes one page of about 300 words for local setup. It takes what is still true from the Claude Code, Codex, Cursor, VS Code and Check the connection pages, and links to each maker's instructions instead of copying menu names.
- The MCP server reference takes the search and fetch tools and the safety list from "What the tool can change". Upgrade takes the 0.9 documentation and `biomcp-python` advice. Blog takes the Articles list.
- Drop the `WRITING.md` rules that require the version in each first paragraph and a recorded run for every command. An unrecorded command must still parse against the program.

## Starts from

`site/src/content/docs/index.mdx`, `getting-started/`, `reference/mcp-server.md` (find its generator first), `upgrade-from-0-9.mdx`, `blog/`, `site/src/styles/brand.css`, `site/src/components/`, `site/WRITING.md`, `site/src/lib/markdown-components.mjs`. Repoint the three links to headings that go: two into Quickstart and one to `#chatgpt`.

## Keeps

Install commands from `site.json` through `InstallLine`, the patient-data warning on every page that shows a query, and all old pages until 1626.

## Proof

- Quickstart and Install run exactly as written with released 1.0.0 in an empty home folder. The search gives three recruiting trials, each with an NCT number.
- No page a reader connects from names another product's menu, plan limit or file name.
- At 320, 820 and 1440 px, light and dark, axe reports nothing and nothing scrolls sideways.
- `make docs-check` and `make site-build` pass.

## Where this stands

The setup pages, the shared styles and the homepage title are done, and a visitor's look at every changed page found faults that are now fixed. It is ready for review and landing. Links to the old examples stay until 1626 removes those pages.

## Report

The setup pages use shared address and warning components. The reference, upgrade guide and blog keep the material needed before the older pages go away. The released installer in an empty Linux home printed BioMCP 1.0.0, all four local client commands ran, and the search returned three recruiting trials.

- **Words stay whole.** `site/src/lib/whole-words.mjs` marks option names, short code words and long IDs when the site is built, and `brand.css` says where each may break. Ordinary words in tables never break. A table too wide for the page scrolls in its own box, which only happens on reference and example pages this ticket did not rewrite.
- **Commands break at spaces.** An option such as `--format` stays on one line.
- **Text.** Quickstart's patient warning sits above its list. "Entity tools" is now "Check that it works", the old anchor still works, and two links go to the MCP reference's tool modes. OMIM is in the list of sources the hosted service leaves out. The Blog's Articles heading is no longer a link.
- **Wide columns.** The theme extends each heading link's click area 8 px past the heading, so a heading that filled its line widened the column. The area now stops at the edge.
- **Fresh pages.** Astro reused pages it had rendered before the code changed, so a reused build folder kept old markup. `site/scripts/astro-build.mjs` now renders every page on each build.
- **Check.** `site/scripts/split-words.mjs` finds a split table word or option. `npm run landing` reports it as L10. The build does not run that check yet.
- **Review fixes.** Text in a copy button that looks like an HTML tag stays unchanged, with a test. Connect an agent now has the Claude Code plugin commands, Genes and proteins says how positions are counted, and Find trials explains a trial's other identifiers; each was only on a page 1626 removes. The MCP reference says typed mode is the default.

In a browser at 320, 390, 820 and 1440 px, all 593 pages had no split word or option and no sideways page scroll. The same check on the earlier build failed 899 times. The changed pages and the open phone menu had no axe findings in light or dark.
