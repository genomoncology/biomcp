# 1670 — Main is ready for the 1.0.2 release

Status: OPEN.

Kind: release.
Milestone: 1.0.2.
Worth: A, because the fixes in 1.0.2 reach nobody until it can be released.
Files: CHANGELOG.md, CITATION.cff, release/notes.md, crates/biomcp-adapters/src/purple_book/, site/src/data/site.json, release/schema-baseline.json and its archive, release/schema-reviews.json

## Outcome

Main holds everything a 1.0.2 release needs, so that the release run only confirms it.

## Decisions

- Nothing here publishes: no tag, no release, no upload, no website deploy. Those wait for Ian's yes.
- **In two parts.** Now: the changelog, the notes, the Purple Book list and the star count. After 1664 lands, and as the last change: the date and the schema baseline.
- The changelog says what changes for a person who uses BioMCP, in the form of the 1.0.1 entry: plain words, what was wrong, what happens now. It covers 1661 to 1669 and leaves out work no user sees.
- It says plainly what got worse or different: later recall pages need up to three requests, a save may be skipped while a large copy goes in, and a disease name that was refused now opens or offers a disease.
- The fault that 1669 fixed was in no release, so the changelog describes how names work, not that fault.
- The Purple Book list becomes the newest month FDA offers, as release/qualification.md says. If FDA has none newer than November 2026, leave it and say so.
- The schema baseline is cut with `make schema-baseline-cut`, never `recut`, because the present one is what 1.0.1 published.

## Proof

- Each changelog line is checked against the program built from main, by running what it describes.
- `make changed-schema-release-check` passes before the cut and `make schema-release-exact` after it.
- The landing gate passes on the final commit.
