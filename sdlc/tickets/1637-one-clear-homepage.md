# 1637 — One clear homepage

Status: COMPLETE.
Landed: f89614c35c52a16d6a319b3ff94cef09ac8d73af

Initiative: a simpler biomcp.org (hosting repository, `sdlc/initiatives/simpler-site.md`).

## Outcome

A visitor sees what BioMCP is, one main thing to do and one other, and no release file names.

## Why

Ian, 2026-12-21, about the live page: "Why are there still three types of buttons for the homepage?... it's got a dark purple button, it's got an outline button, and it just has a link for Install and Quick Start. I'm confused, and then those stupid long names for the releases are still there." This part of 1625 goes first and alone, so it can go live before the rest.

He then asked: "Why doesn't the homepage have a hamburger or something for diving into the full documentation and for getting to the repo?" and "I like knowing how many stars there are on the repo from the home page." The homepage uses Starlight's `splash` template, which has no menu, and the header hides the GitHub link on small screens.

## Decisions

- The homepage has the same header as every other page. On a phone or tablet, the menu button opens the full documentation menu. On a wide screen, the header shows a Docs link.
- The GitHub link shows at every width, on every page, with the repository's star count beside it, such as "GitHub ★ 701".
- The count is written into the page when the site is built, from a number kept in `site/src/data/site.json`. One small script updates that number and is run before each site deploy; the build itself never calls GitHub. Visitors' browsers don't call GitHub either. If the number is missing, the link shows without it.
- Use the approved text in the hosting repository's `sdlc/data/simpler-site/homepage.md` and the picture `homepage-mockup-ipad.png`.
- Two buttons of the same size and style. Install and Quickstart are not a third kind of link beside them; they appear once, in the text or the menu.
- No downloads, release files or version-specific names on the page.
- No version number anywhere on the homepage, its title, its description or its header. Ian: "The version number shouldn't be on the homepage."
- `site/src/styles/components.css` starts here with the button and address box. 1625 adds the rest.
- Links go to pages that exist today, so this doesn't wait for the page cuts.

## Starts from

`site/src/content/docs/index.mdx`, `site/src/styles/brand.css`, `site/src/components/`, `site/scripts/check.mjs`, `site/WRITING.md`.

## Keeps

The patient-data warning, and every other page.

## Proof

- At 820 × 1180 the page is at most 1.3 screens tall and has both buttons on one row at equal size. It is 2.5 screens today.
- The built page's text, title and description contain no BioMCP version number. They do today.
- The built page contains no `.tar.gz`, `.zip`, `.whl`, `.mcpb`, `darwin`, `x86_64` or `aarch64`. It does today.
- At 390 and 820 px, tapping the menu button on the homepage opens the documentation menu, and tapping a page in it opens that page. Neither is possible today.
- At 390, 820 and 1440 px the header shows the GitHub link and the count from `site.json`, and with the count removed it shows the link alone.
- At 390, 820 and 1440 px, light and dark, axe reports nothing and nothing scrolls sideways. Save the six pictures with the job, for Ian.
- `make docs-check` and `make site-build` pass.

## Where this stands

Give visitors two equal actions, a copyable address, six questions and guidance on checking answers.
Remove the third action, release details, install section and terminal example from the homepage.
Check the built HTML, six browser views, accessibility, docs and site build. Use neutral wording in ticket 1623 so the documentation check can run.
Use the documentation sidebar on small screens and add Docs and the GitHub star count in the shared header. Check menu navigation and the count fallback in a browser.
This also needs component registration in site/astro.config.mjs, the count in site/src/data/site.json and its refresh script in site/scripts/. Check that the page and metadata omit the version.
Remove the retired hero's renderer from site/src/lib/markdown-components.mjs, its example under site/examples/home-trials and the mention in site/README.md. Document the star refresh there.
