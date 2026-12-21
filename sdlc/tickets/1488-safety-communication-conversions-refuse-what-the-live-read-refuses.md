# 1488 — Safety communication conversions refuse what the live read refuses

Status: COMPLETE.
Landed: ed168368c3c00dcd2ed3ce38a51a3e3ce5552f3f

## Outcome

The FDA safety communications conversion refuses exactly what BioMCP's live read refuses: an index link outside `/drugs/` and a page with no visible text.

## Why

1487's review found two inputs the live read refuses, but only while fetching, that the conversion `fda_dsc::to_communication` still returns as a record. A conversion must produce what the live read produces for the same input.

## Starts from

The live fetch path's link and page checks in the safety communications adapter. Move them into the mapping both paths share, so they run once.

## Keeps

Reply JSON, and everything else the live read and the conversion accept today.

## Proof

Two synthetic conversion tests, one per input, refused on the branch and returned on main. The safety communication cases pass, and so do the fast check and the docs check.

## Report

- The two checks now live in the mapping the get and the conversion share. `page::drugs_page` decides whether an index link names one of FDA's `/drugs/` pages; the live page read and `fda_dsc::to_communication` both call it before reading the page. `read_map::communication` admits the page's visible text and lays the index row over the page, refusing a page with none; the live get and the conversion both call it. The page path and page text are no longer fetch-only fields, since the conversion now reads them.
- The live read is unchanged: the get still refuses both inputs as a bad reply, the page read still turns path syntax its segment encoder refuses into an input error before the `/drugs/` check, and search still keeps a row whose page has no visible text, as before.
- A `.` or `..` step in a link leaves `/drugs/`, and a link holding `%`, `\` or a control character is one the fetch layer's segment encoder refuses, so the shared check refuses all of them too (`%`, `\` and control characters added in review). The live read still meets the encoder first, so it refuses them as an input error, as before.
- Tests: `crates/biodata-convert-example/tests/safety_communication_replies.rs`, two synthetic cases, each beside a copy that converts. `drug_replies.rs` is at the file limit, so they are a file of their own, listed in the placement list and architecture 10.4. That list is at its 600-line limit, so the entry for `crates/biomcp-types/tests/schemas/registry.rs`, which holds no test, was removed from both.
- Reply JSON is unchanged. No wrappers.txt or allow-list entries were added.
- After 1454 landed, the test file is a module of the conversion example's one test program (`tests/convert_example.rs`), so its tests run as `safety_communication_replies::...`.
