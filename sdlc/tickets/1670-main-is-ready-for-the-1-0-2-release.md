# 1670 — Main is ready for the 1.0.2 release

Status: COMPLETE.
Landed: 420811251517a80ad5dbf85197620c3c210ae766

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

## Where this stands

- **What changes:** the 1.0.2 entry in `CHANGELOG.md` and the saved star count. After 1664 lands, the release date and the schema baseline.
- **What gets deleted:** nothing.
- **What proves it:** each changelog line, run live on the program built from this branch and, for what it says about 1.0.1, on the published 1.0.1.

### First part

- **Changelog.** It leaves out 1667 (the website's star count) and 1668 (our nightly check), which change nothing in the program.
- **The 1664 passages** (the section "Hosted servers" and the last line of "What is slower or different") were written from its branch and checked again after it landed; see the second part.
- **Purple Book list: left as it is.** On December 24, 2026, FDA's download page offers November 2026 as its newest month, and BioMCP already ships November. No data file was downloaded.
- **Star count:** 701 to 706.
- **Release notes:** nothing to add. They already have a line for each of 1661, 1662, 1663, 1665, 1666 and 1669, and 1664 brings its own.
- **Each line was run live on December 24, 2026,** except the ones that wait for 1664. The 1.0.1 side ran on the published 1.0.1, 21 commands. The same 21 ran on this branch's program (job 4941), and four more (job 4943): the sentence that says why a label was chosen, SEER `incidence` and `survival` without `--source`, and a recall page typed by hand. I read the replies, not only the exit codes. Two corrections came from this: 1.0.1 did not refuse every disease name, and FDA's count of minoxidil labels moved from 288 to 293, so the line gives only the 27 with the warning.
- **Read from recorded cases or the closed ticket, not run live:** that a recall page can need three requests and can fail, and that its error offers the same call again (`drug/recall-brand-unread` and 1666).
- **Checks passed in job 4941:** the recorded cases for these changes, `compatibility-check`, `docs-check` and `site-build`. `changed-schema-release-check` exited 0 in under a second, because this branch changes none of its inputs, so it compared nothing. The full comparison is part of the second half.

### Second part

- **Date:** December 24, 2026, in `CHANGELOG.md` and `CITATION.cff`. If the release is published on another day, both change.
- **1664 landed** and is merged here. Its section stands as written. The last line now says how long a question waits to save, about three seconds, because the review settled that after I wrote it. The PM's live renewal with the landed program (job 4959) bears the section out: at 1,024 MB all 15 copies were renewed in 145 seconds, the program used 186 MiB at most, none of 140 health checks failed, and all 351 questions were answered, the slowest in 0.46 seconds. That 1.0.1 was killed at 1,024 MB comes from 1664's ticket.
- **Schema baseline** cut from main's 683d1261d with `make schema-baseline-cut` (job 4960): 331 schemas, equal to that commit's byte for byte. The full comparison with 1.0.1 passed before the cut and `make schema-release-exact` after it. No schema has a new major version, so the release notes list none.
- **The changelog's 21 commands were run again** on the merged program, in the same job, with the same answers.
- **Job 4960 ended as failed** for one reason: I named two test programs that don't exist, so two of 1664's test groups never started. They run under their right names at the start of the last check.
- **If main changes a reply schema before the release,** the baseline needs `make schema-baseline-recut`.

### Review

- **Added to the changelog and release notes:** a `get variant` that names a section and fits two or three records can now be `complete`, where 1.0.1 said `partial`, and it sends more requests. The changelog now says what FAERS and MONDO are.
- **Job 4964 also ended as failed,** because `cache_contention` is a file's name and no test has it in its own name. Those tests ran in the same job, in the stage that runs every case, and passed.
