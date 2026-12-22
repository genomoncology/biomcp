# 1655 Abstracts in Markdown replies show the reader's own Markdown marks as text
Status: COMPLETE.
Kind: bug
Caused by: 0348
Milestone: 1.0.1.
Worth: B, because abstracts are hard to read in the Markdown view.
Reported by: the builder of 1630, reading the code on 2026-12-22. Confirmed on released 1.0.0, live: `get article 32955177 --format md` prints `\*EGFR\*` and `\\[CI\\]` in the abstract.
Found in: 1.0.0.
Files: crates/biomcp/src/view/escape.rs, crates/biomcp/src/view/mod.rs, crates/biomcp/src/view/tests.rs, tests/cases/article/get/card.yaml, release/notes.md

## Outcome

A person reading an abstract or article text with `--format md` sees `[95% CI]` and TP53, not `\\\[95% CI\\\]` and `\*TP53\*`.

## Cause

`crates/biomcp-adapters/src/jats/markdown.rs` already writes abstracts and article text as Markdown: `*` for italics, `**` for bold, and a backslash before `[`, `]`, `*`, `_` and a backtick. The schema marks these fields `"format": "markdown"`. The view in `crates/biomcp/src/view/` then escapes that text again as if it were plain, so every mark and backslash shows.

1630 handled only the `&lt;` and `&gt;` this reader writes, because its outcome names them. It left the rest.

## Keeps

Source text can never form a heading, list, table, link or HTML. JSON replies don't change, including the text the `fetch` tool returns.

## Proof

A case with a bracketed interval and an italic gene name in an abstract expects the plain words in `--format md`, and fails today.

## Report

- `crates/biomcp/src/view/marks.rs` turns the article reader's Markdown back into the words the source wrote: it drops bare `*` and `**` and the reader's own backslashes. The view then escapes those words once. A star the source wrote arrives as `\*` and stays.
- It reads only fields the schema marks as Markdown, in the card, text and citation evidence replies of articles. Trial text is untouched. The text `fetch` returns still uses its own form, which a test now also pins for tables.
- **Brackets (PM ruling, December 22, 2026):** `[` and `]` are plain everywhere, so an abstract reads `[95% CI 7.2-11.0]`. A backslash stays on `]` before `(`, `[` or `:` (a link, an image, a link or footnote definition), and on `[` in a task box, a footnote or a double bracket. Help text keeps its own rule.
- That changes three expectations written by 1630: `[18F]FDG` in `view/tests.rs`, the link and image in `source_text.rs`, and the link in `tests/cases/saved/notes.yaml`. Each now has one backslash, before the `]` of a link, and none elsewhere.
- **Failing first:** `tests/cases/article/get/reader-marks.yaml`, a made-up abstract, printed `\\\[95% CI 7.2-11.0\\\] in \*TP53\*-mutated` on the 1630 branch. It passes now, and its JSON step expects the same text as before.
- **Real parser:** the hostile text test now also holds links, images, definitions, footnotes, task boxes and double brackets, read with those features on. None adds an element in a paragraph, a list item or a table cell, nor in article text with the reader's marks around it.
- Live, `get article 32955177 --format md` shows `epidermal growth factor receptor (EGFR)` and `confidence interval [CI]` with no marks.
- **Left as it was:** article text still shows the reader's heading, list and table marks as text, such as `\#\# Results`. The reader does not escape those characters in source text, so the view can't tell whose they are.
