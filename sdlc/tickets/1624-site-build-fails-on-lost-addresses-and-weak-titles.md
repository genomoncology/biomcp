# 1624 — Site build fails on lost addresses and weak titles

Status: COMPLETE.
Landed: 41d187769640d525857e76c5942fbd1502a09c47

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

## Where this stands

The build checks rendered metadata, preserves all 592 published page addresses and writes direct 301s for pages and Markdown. Help checks read redirects at the selected Git revision.
No pages, existing checks or help text were removed. Lengths are advisory until 1627. The 122 long titles include 109 exempt reply formats.
The original build accepted a duplicate rendered title. The fixture in `site/scripts/check.test.mjs` checks the diagnostics on a private copy. The two Make targets and a Git tree replacing the gene page with a direct redirect cover the real site and help links.

The site now declares `entities` 4.5.0 directly to count decoded HTML characters. It was already locked at that version. No installed version or dependency flagged in 1636 changes. The package manifest, lockfile and `release/toolchain.json` carry the same pin.

`make docs-check` stopped at an existing machine reference on line 35 of ticket 1623. Replace that line with the same build restrictions in neutral terms so the repository-wide publication check can run unchanged.
