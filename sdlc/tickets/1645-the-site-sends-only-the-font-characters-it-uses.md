# 1645 — The site sends only the font characters it uses

Status: COMPLETE.
Landed: ee54662f474e54912e1596a54d98f211c739608c

## Outcome

A first visit to the homepage downloads about half as much. The pages look the same.

## Why

With compression on, a first homepage visit is about 217 KB, and an estimated 180 KB of that is fonts. The font files hold characters the site never uses. The logo font is a whole font for the six letters of "BioMCP".

## Decisions

- Serve every font as WOFF2, cut to the characters the site uses plus Latin, Greek and the arrows and signs that scientific text needs. The logo font keeps only the letters of the logo.
- The cut fonts are built from the full files by a script in the repository, so they can be made again. The full files stay in the repository but are not served.
- The build fails if a page uses a character that a cut font lacks and the full font has.
- Keep each font's license file and follow its terms, including any reserved font name.
- Font addresses change when the file changes, so a browser may keep them for a long time.

## Measured before

Full file to cut WOFF2, in bytes: logo 36,108 to 1,588; headings regular 32,820 to 12,704 and bold 33,212 to 12,596; text regular 27,876 to 10,984 and bold 27,940 to 11,272; code regular 96,492 to 36,440 and semibold 96,612 to 36,744.

## Proof

- Bytes for a first homepage visit, before and after, on the same simulated phone connection.
- Pictures of the homepage, a guide, a command page and a page with Greek letters, at 390 and 1440 px, light and dark, before and after: no visible change.
- `make docs-check` and `make site-build` pass.

## Report

- **Characters.** The 592 built pages use 21 characters outside plain ASCII, and no page has a Greek letter yet. The served fonts keep Latin, Greek, dashes and quotes, superscripts and subscripts, arrows and common mathematical signs. Only the code font has Greek, before and after; the text and heading fonts never did. Box-drawing signs are left out, and the build names the page and the character if one is used.
- **Licenses.** All four families are under the SIL Open Font License 1.1, and none reserves a font name, so the cut files keep their names. The repository had no license files for them; they are now in `site/public/fonts/`, and each cut file keeps its copyright and license records.
- **Late main text.** On a connection that is really slowed, the homepage's main paragraph shows about 1.7 s in, before any text font arrives, both before and after this change. So a late font swap does not delay it. Lighthouse's estimate differs because its fast test server delivers the fonts before the browser's second paint, where the paragraph often lands, and the estimate then charges the paragraph for them. With no web fonts at all the estimate was 0.8 to 1.1 s. Loading every font early made the first paint about 0.3 s later on the slowed connection, so only the logo font (under 2 KB) loads early.
- **Movement when fonts arrive.** The reader's own Arial, Roboto, Menlo or Consolas now stands in, scaled to the site font. With Roboto the homepage keeps every line. With Arial one table row on a phone still gains a line, and some long headings still wrap differently.
- **Review.** The build check listed pages from their source files and so skipped the 404 page. It now reads every built page.
