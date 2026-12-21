# 1626 — Remove 186 pages with direct redirects

Status: OPEN.

Depends on: 1624
Depends on: 1625

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

The site has about 248 pages, and every removed address redirects once to the closest page that remains. Reply formats are files for programs, explained on one short page.

## Why

Ian, 2026-12-21: "I agree with greatly stripping down the number of pages on the website. Make sure we're doing it in an SEO-friendly way as well."

On the same day `/reference/schemas/types/` crashed Safari on an iPhone again and again, and Ian asked: "That whole reference types section is really hard to read. What's the point of it for a user?" That page is 1.5 MB with about 28,600 elements and 640 entries in its own contents list. The next largest page is 287 KB. Its size is the likely cause of the crash; it hasn't been reproduced on a phone.

## Decisions

- Remove exactly the pages listed as `old` in `redirects.csv` (hosting repository, `sdlc/data/simpler-site/`): 157 help pages, 19 entity pages, 7 client pages, the 0.9 page, Use cases and the Articles index.
- `redirects.csv` replaces the targets in `redirects.json`. It has 648 rows, no chains, and covers all 137 current redirects. Its two `/connect` rows belong to the server and stay out.
- The reference generator stops making the 157 pages. `/reference/commands/help/` holds their useful content.
- The generated `/reference/schemas/` pages go. The site serves the JSON Schema files themselves at `/schemas/NAME.json`, from `crates/biomcp-types/schemas`. `/reference/schemas/` stays as one short page: what a reply looks like, with one example, how to read `status` and `problems`, and a plain list of links to the files.
- Each removed reply-format address redirects once to that page. Add those rows to the redirect map; `redirects.csv` was written before this decision.
- The build fails when a page's HTML is over 400 KB or has more than 8,000 elements, and names the page. Print today's largest ten first, and explain any change to these limits.
- `llms.txt` lists guides, Answers and sources, one link to the command list, and opens with the paragraph in `seo.md`. Relax the check that every page is listed to match.
- Markdown copies no longer show `goal`, `reader` or `verified`. The server keeps them out of search results (hosting 0184).
- Don't change the program's links here. Released copies need the redirects either way.

## Starts from

`site/scripts/gen-reference.mjs`, `site/src/data/redirects.json`, `site/product.config.mjs` (menu, `spine`, `sectionNames`), `site/scripts/agent-files.mjs`, `site/scripts/check.mjs`, `site/src/components/Head.astro`, `site/astro.config.mjs`.

## Keeps

Every kept address, `llms-full.txt`, `llms-reference.txt`, and a working answer for each reply-schema link the program prints.

## Proof

- Expected: about 248 pages, with the exact count written here before building; no generated schema page; every schema file opens at its address and equals the checked-in one; `dist/redirects.json` holds the `redirects.csv` rows without `/connect`, plus one row for each removed reply-format address and its `.md` copy.
- The size check fails on today's site and names `/reference/schemas/types/`.
- 1624's address check passes with no exception.
- Every documentation link the 1.0.0 program prints resolves in at most one redirect.
- `make docs-check` and `make site-build` pass.
