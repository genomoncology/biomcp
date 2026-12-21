# 1645 — The site sends only the font characters it uses

Status: OPEN.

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
