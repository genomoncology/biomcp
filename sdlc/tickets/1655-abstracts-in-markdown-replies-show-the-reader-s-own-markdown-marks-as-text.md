# 1655 Abstracts in Markdown replies show the reader's own Markdown marks as text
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
