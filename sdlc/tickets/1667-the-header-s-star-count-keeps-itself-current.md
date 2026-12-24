# 1667 — The header's star count keeps itself current

Status: COMPLETE.
Landed: c9be18169390f97e51eb7956d6a335ba85f0f876

Kind: bug.
Milestone: 1.0.2 (the website).
Worth: B, because every page shows a star count that is wrong as soon as someone adds a star.
Reported by: Ian, December 23, 2026: biomcp.org said 701 stars while GitHub had 705.
Files: site/src/components/Repository.astro, one small site script, site/scripts/check.mjs, the release steps in sdlc/decisions/ or docs that name update-stars.mjs

## Outcome

The star count in the site's header keeps itself current, and the page never waits for it.

## Cause

The number is fixed text in `site/src/data/site.json`. It changes only when someone runs `site/scripts/update-stars.mjs`.

## Decisions

- The page shows the saved number at once, as now.
- A small script then asks the site's own server for `/stars.json`, which holds `{"stars":705}`. If the answer is a whole number of 0 or more, it replaces the saved one.
- The build writes the saved number to `stars.json`, so the file exists wherever the site is served without our server, such as a local build. On biomcp.org the server's own answer is used instead.
- On any failure the saved number stays, with no error shown.
- The console stays empty whenever the request succeeds, whatever the value. In three cases the request itself fails and the browser writes its own line, which the page can't stop: a 404, which our server gives for the seconds between its start and its first count; a 500; and a connection that drops partway. That is acceptable.
- **The page never asks GitHub.** The content policy (`connect-src 'self'`) stays as it is.
- The count keeps its width, so nothing in the header moves when it changes.
- Running `update-stars.mjs` becomes a step before each site release, so the saved number starts close.

## Proof

- Browser tests: a new count replaces the saved one; a 404, a slow reply and a bad value each leave the saved one; with scripts off the saved one shows.
- The only request the page adds is to its own site.
- Page weight and layout shift stay within the site's limits, on a phone and a desktop.

## Where this stands

Built and ready for review. Not landed. The saved count is 701.

- **What changed:** the header shows the saved count at once. The page then asks its own site for `/stars.json` and shows that count if it is a whole number of 0 or more. On anything else, or no answer in five seconds, the saved count stays.
- **The built file:** the site's build writes `stars.json`, `{"stars":701}`, from `githubStars` in `site/src/data/site.json`. The site's check fails if the file is missing or holds another count. On biomcp.org the server's own answer comes before any built file.
- **What was deleted:** nothing that main has. No dependency was added.
- **The release step:** `release/qualification.md` says to run `update-stars.mjs` when the release's version is set.

**The console.** It stays empty whenever the request succeeds, whatever the value, and when the page gives up after five seconds. In three cases the request itself fails, the browser writes its own line and the page can't stop it, so those tests check only that the saved count stays:

- a 404, which the server gives for the seconds between its start and its first count;
- a 500;
- a connection that drops partway through the reply.

**Room for four digits.** The space is kept from the start, so 701 has one digit's width of space after it. Going from 9999 to 10000 while a page is open would move the header by one digit.

Files beyond the list above: `site/scripts/host-files.mjs` (writes `stars.json`), `site/scripts/check.test.mjs` (the check catches a wrong `stars.json`), `site/src/styles/components.css` (the count's width), `site/scripts/stars.test.mjs` (the browser test), `site/scripts/browser.mjs` (each test gets its own server, which can answer `/stars.json`), `site/README.md` and `release/qualification.md` (the release step).

### What ran

| Check | Result |
| --- | --- |
| `stars.test.mjs`: 701 to 705 and 999 to 1000, on two pages at 320, 390, 820 and 1440 px, light and dark; the built file; three failed requests; nine bad values; a slow reply; scripts off | 47 of 47 passed |
| The built file's test with `stars.json` taken out of the build | failed, as it should |
| `address.test.mjs` and `questions.test.mjs`, which share the changed browser helper | 36 of 36 passed |
| `make site-build`, with the site's checks of files, sizes, links, addresses and `check.test.mjs` | passed |
| `make docs-check` | passed |
| Page limits, home and quickstart: speed, layout shift, accessibility, 320 px and no scripts | passed; layout shift 0.000 and 0.003, limit 0.05 |
| Page weight | quickstart: script 31.4 KB, limit 30. Both pages: 5 font files, limit 2 |

On main the page never asks for a count, so the tests that change it fail there. The page limits and the test without the file ran on a build of the pages alone, before the last commit, which changed only tests and docs.

Not run: Safari or Firefox, a page beside the real server's `/stars.json`, the live site, `update-stars.mjs`, and the landing gate.

**Already over the limit:** the live site breaks the same script and font file limits without this change. Bringing them down is separate work.
