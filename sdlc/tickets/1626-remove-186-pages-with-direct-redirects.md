# 1626 — Remove 186 pages with direct redirects

Status: OPEN.

Depends on: 1624
Depends on: 1625

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

The site has 406 pages, every removed address redirects once to the closest page that remains, and reply-format pages stay open but out of the way.

## Why

Ian, 2026-12-21: "I agree with greatly stripping down the number of pages on the website. Make sure we're doing it in an SEO-friendly way as well."

## Decisions

- Remove exactly the pages listed as `old` in `redirects.csv` (hosting repository, `sdlc/data/simpler-site/`): 157 help pages, 19 entity pages, 7 client pages, the 0.9 page, Use cases and the Articles index.
- `redirects.csv` replaces the targets in `redirects.json`. It has 648 rows, no chains, and covers all 137 current redirects. Its two `/connect` rows belong to the server and stay out.
- The reference generator stops making the 157 pages. `/reference/commands/help/` holds their useful content.
- The 159 `/reference/schemas/` pages get `noindex` and leave the menu, sitemap and `llms.txt`. The Reference page links to them once.
- `llms.txt` lists guides, Answers and sources, one link to the command list, and opens with the paragraph in `seo.md`. Relax the check that every page is listed to match.
- Markdown copies no longer show `goal`, `reader` or `verified`. The server keeps them out of search results (hosting 0184).
- Don't change the program's links here. Released copies need the redirects either way.

## Starts from

`site/scripts/gen-reference.mjs`, `site/src/data/redirects.json`, `site/product.config.mjs` (menu, `spine`, `sectionNames`), `site/scripts/agent-files.mjs`, `site/scripts/check.mjs`, `site/src/components/Head.astro`, `site/astro.config.mjs`.

## Keeps

Every kept address, `llms-full.txt`, `llms-reference.txt` and reply-schema links printed by the program.

## Proof

- Expected: 406 pages; 247 in the sitemap; 0 schema pages in the menu, sitemap or `llms.txt`; `dist/redirects.json` holds 646 rows equal to `redirects.csv` without `/connect`.
- 1624's address check passes with no exception.
- Every documentation link the 1.0.0 program prints resolves in at most one redirect.
- `make docs-check` and `make site-build` pass.
