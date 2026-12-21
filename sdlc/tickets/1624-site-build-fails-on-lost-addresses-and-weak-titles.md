# 1624 — Site build fails on lost addresses and weak titles

Status: OPEN.

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

The site build fails when any address biomcp.org ever published has neither a page nor one direct redirect, and lists every title and description that is missing, repeated or too long.

## Why

About 186 pages are about to go (1626). These checks come first so the cut can't lose an address.

## Decisions

- PM decision 2026-12-21: add every page address of the 1.0.0 site to `site/src/data/old-addresses.txt`. The list only grows.
- Limits: title 60 characters, description 155. Reply-format pages (`/reference/schemas/`) are exempt from length, not from being unique.
- Until 1627, length problems are printed, not fatal. Missing or repeated ones fail now.
- The build writes `dist/redirects.json` for the server: `{"/old/": {"status": 301, "target": "/new/"}}`, including the `.md` addresses. A target must be a built file or one of the server's own pages: `/privacy`, `/terms`, `/support`. Moving the site to a commit with this file waits for hosting 0184.
- `published_help_routes_exist` accepts an address with a direct redirect, because released 1.0.0 programs keep linking to pages 1626 removes.

## Starts from

`site/scripts/check.mjs`, `site/scripts/host-files.mjs`, `site/src/data/redirects.json`, `site/README.md`, `crates/biomcp/src/grammar/reference.rs` (`published_help_routes_exist`, `site_routes`).

## Keeps

Every existing check, and the program's behavior and help text.

## Proof

- Expected on today's site: 592 pages, none missing or repeated, 122 long titles and 49 long descriptions. Explain any difference before changing the numbers.
- Fixture: deleting one page without a redirect fails and names it; a redirect to a redirect fails; two pages with one title fail.
- The help-route test passes today, and still passes in a fixture where `/user-guide/gene/` is only a redirect.
- `make docs-check` and `make site-build` pass.
