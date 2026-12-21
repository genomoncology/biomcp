# 1489 — BioMCP's own fields in the closing lists carry reasons in the wrapper list

Status: COMPLETE.
Landed: e8ed31eeca96716500615f38929bf2bbb6b073e4

## Outcome

The 120 entries classed (a) in `sdlc/records/2026-12-12-closing-classification.md`, plus the mis-flagged `ArticleResolution.Resolved.card`, leave the pending lists and appear in `wrappers.txt` as `Type.field | REASON` lines. Each reason says what BioMCP adds: a request echo, paging, a count, a position or offset, its own declaration or help text, a read state, or an envelope or problem field. The lines that remain are split into one pending list per closing ticket (C2 to C5, as the record assigns them), with `PENDING` numbers placed so that each of those tickets edits only its own lines. The four can then land in one batch without a merge conflict.

## Why

The guard's own instruction for a field BioMCP adds: "if BioMCP adds it, add the line `{exception} | REASON` to wrappers.txt". Families A, C, D, F, G, J, K, L and M did this for their own lines. The release needs zero pending entries.

## Starts from

The record's per-entry lines and reasons, and existing `wrappers.txt` reasons for the same kind of field. The ratchet in `crates/biomcp/tests/ratchets/content_types.rs` requires each list's `max:` to equal its line count and never to rise.

## Keeps

No code or reply change. A line moves only when the field holds only what BioMCP adds; never write `seeded` as a field line's reason. The four lines where this disagrees with 1462 are explained in the report.

## Proof

The content-type ratchet; the ratchets stage (1483 maps a list-only change there); the fast check.

## Report

**What moved.** 119 of the 120 lines the closing record classed (a), plus `ArticleResolution.Resolved.card`, left the pending lists and are in `wrappers.txt`, each with its own reason saying what BioMCP adds (request echo, paging, a count it computes, a position or offset, its own declaration or help text, a read state, or an envelope or problem field). None says `seeded`. I read each field's declaration and where it is filled. None of these 120 holds a publisher's value. The review sent `EvidenceParagraph.markdown` back (below).

**Lines to look at hardest.** These are BioMCP's own, but they come closest to a publisher's value:
- `ErrorDetail.valid_values_by_source` lists ClinGen's and GenCC's classification labels. They sit in BioMCP's table of filter values it accepts (`biomcp-query/src/disease/validity_classification.rs`) and appear only when BioMCP refuses the caller's value. BioData holds those labels as plain `Text`, so there is no BioData type to hold here.
- `Problem.record` holds a record's ID, but only to point at the record whose field BioMCP refused.
- The Allele Registry's `Resolution.Rejected.0` holds the registry's refusal code, plus the reference base it expected when that code is `IncorrectReferenceAllele`. It explains why the caller's notation failed and is never kept as a variant fact.
- `SyncResult.etag` and `.last_modified` are HTTP cache validators that BioMCP keeps to re-check its copy. The transport crate holds them too.
- `EvidenceParagraph.markdown` was moved here first as a text window. The review sent it back to `pending/z5_variant_author.txt` for C5: it is a verbatim slice of the article paragraph's Markdown, so the publisher's text even though BioMCP picks the slice. The record's entry and its PM decisions say so.

**Where this disagrees with 1462 (four lines).** 1462 left these on its pending list as publisher values:
- `fda_signals::Signals.unread` and `DrugSafetySignalPage.unread_quarter_ids` list the quarters BioMCP failed to read. BioMCP spells each one itself as `Q{n} {year}` (`fda_signals/archive.rs` `identifier`), and they sit beside `unread_quarters` and `Signals.unpublished`, which are already wrapper lines.
- `who_eml::Listings.hidden` and `SearchResults.hidden` are flags BioMCP sets when the eEML page counts matches but shows none (`who_eml/search.rs:33`). They only add scope guidance (`biomcp-query/src/drug/who_eml.rs:22`) and never reach reply JSON.

**The split.** The 43 lines left are in one list per closing ticket, numbered by the record's C2 to C5:
- `pending/z2_drug.txt` (7, 1490)
- `pending/z3_release.txt` (10, 1491)
- `pending/z4_count_trial.txt` (10, 1492)
- `pending/z5_variant_author.txt` (16, 1493, including `EvidenceParagraph.markdown`)

The 14 old family files that are now empty are deleted, along with their `PENDING` entries; the ratchet allows this, since a missing list reads as empty. The exception is `a_adverse_events`, kept at 0 because `scripts/test_check_paths.py:336` names its file, and that script is outside this ticket's files while 1454 is in flight. Z-1 (1494) deletes that assertion and the folder.

In `content_types.rs`, each `PENDING` entry has its own line with a comment line between any two. So each closing ticket changes only its own number, from N to 0, plus its own list file.

**Merge proof.** In a scratch clone I made four throwaway branches from this commit. Each emptied one list to `max: 0` and set its number to 0. Merging all four with git gave no conflict, both as one octopus merge and one after another, and the two results were identical. As a control, I removed the comment lines between entries and merged two such branches; that conflicted in `content_types.rs`. None of these branches were pushed.

**Jobs.** See the handoff.
