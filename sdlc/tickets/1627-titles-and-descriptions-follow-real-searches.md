# 1627 — Titles and descriptions follow real searches

Status: COMPLETE.
Landed: 0807a9787cc836391d86e9609da1efe736c8484e

Depends on: 1626

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

Each of the 247 listed pages has its own title and description from `titles.csv`, and the build fails if one goes missing, repeats or runs long.

## Decisions

- Call the product "BioMCP", with no version number, in every title, description and paragraph (Ian, 2026-12-21: "Don't refer to BioMCP as BioMCP 1.000, whatever. Like, the version number doesn't matter."). A version stays only where a reader needs it: the upgrade page, release notes, the output of `biomcp version`, and a note that something needs a newer version. The site check fails on any other.

- Use `titles.csv` (hosting repository, `sdlc/data/simpler-site/`). Titles are complete: the site adds no "| BioMCP". Its four hosted rows belong to hosting 0187.
- The browser title may differ from the visible heading. Answers pages keep their question as the heading.
- Generated pages take titles from their generator's data, never by hand.
- Answers open with the answer, not the shared paragraph. The pages about an MCP server give `https://biomcp.org/mcp` before local setup.
- Answers use `TechArticle`, since Google reserves question markup for pages where users submit answers. The homepage uses `WebSite` and `SoftwareApplication` with price 0, license and GitHub link. No rating or FAQ markup.
- 1624's length notices become failures.

## Starts from

`site/src/components/Head.astro`, `site/astro.config.mjs`, `site/scripts/gen-reference.mjs`, `site/scripts/gen-answers.mjs`, `site/questions/`, `site/scripts/check.mjs`, front matter under `site/src/content/docs/`.

## Keeps

Addresses, headings, canonical links and social cards.

## Proof

- Every row of `titles.csv` except the four hosted ones equals the built `<title>` and description. Expected: 247 matches, longest title 60, longest description 155, no repeats, and no "BioMCP 1.0" in any description.
- A 61-character title in a fixture fails the build.
- The structured data on the homepage, one Answers page and one source page parses, and holds no `QAPage`.
- `make docs-check` and `make site-build` pass.
