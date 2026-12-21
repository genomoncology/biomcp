# 1625 — New homepage and one page for connecting an app

Status: OPEN.

Depends on: 1624

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

The homepage, Connect your AI app, Claude Desktop, Install and Quickstart say what the approved rewrites say, in one consistent look, and nothing needed is left only on a page 1626 will remove.

## Decisions

- Use the approved text in the hosting repository's `sdlc/data/simpler-site/` (`homepage.md`, `use-the-mcp.md`, `claude-desktop.md`, `install.md`, `quickstart.md`, and the picture `homepage-mockup-ipad.png`). Keep the page addresses; save as `.mdx`.
- Ian, 2026-12-21: no downloads on the homepage; "Just tell them generic steps that will not go out of date. And the focus for Claude Desktop should be remote MCP."
- PM decision 2026-12-21: `site/src/styles/components.css` holds the one set of shared styles: header, button, address box with copy, notice, table. Hosted pages use an exact copy (hosting 0187), so it depends on nothing in Starlight. `brand.css` keeps only Starlight settings.
- The homepage has two matching buttons and no empty bands.
- Connect an agent becomes one page of about 300 words for local setup. It takes what is still true from the Claude Code, Codex, Cursor, VS Code and Check the connection pages, and links to each maker's instructions instead of copying menu names.
- The MCP server reference takes the search and fetch tools and the safety list from "What the tool can change". Upgrade takes the 0.9 documentation and `biomcp-python` advice. Blog takes the Articles list.
- Drop the `WRITING.md` rules that require the version in each first paragraph and a recorded run for every command. An unrecorded command must still parse against the program.

## Starts from

`site/src/content/docs/index.mdx`, `getting-started/`, `reference/mcp-server.md` (find its generator first), `upgrade-from-0-9.mdx`, `blog/`, `site/src/styles/brand.css`, `site/src/components/`, `site/WRITING.md`, `site/src/lib/markdown-components.mjs`. Repoint the three links to headings that go: two into Quickstart and one to `#chatgpt`.

## Keeps

Install commands from `site.json` through `InstallLine`, the patient-data warning on every page that shows a query, and all old pages until 1626.

## Proof

- Quickstart and Install run exactly as written with released 1.0.0 in an empty home folder. The search gives three recruiting trials, each with an NCT number.
- The homepage at 820 × 1180 is at most 1.3 screens tall, has both buttons on one row at equal size, and names no release file. It is 2.5 screens today.
- No page a reader connects from names another product's menu, plan limit or file name.
- At 320, 820 and 1440 px, light and dark, axe reports nothing and nothing scrolls sideways.
- `make docs-check` and `make site-build` pass.
