# 1630 Markdown replies show plain characters and line breaks

Status: COMPLETE.
Landed: 069f0c1dc14a520a7a030960e4b3592c55e38790
Kind: bug
Caused by: unknown
Milestone: 1.0.1.
Worth: B, because the newcomer could not read variants and abstracts in the Markdown view.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 4.
Found in: 1.0.0.
Files: crates/biomcp/src/view/escape.rs, crates/biomcp/src/view/mod.rs, crates/biomcp/tests/runner/source_text.rs, crates/biomcp/tests/runner/source_terms.rs, tests/cases/trial/markdown-punctuation.yaml, tests/cases/drug/ema-text.yaml, tests/cases/saved/notes.yaml, release/notes.md, crates/biomcp/src/mcp/research/text.rs, crates/biomcp/src/view/article.rs, crates/biomcp/src/view/tests.rs, crates/biomcp/tests/ratchets/placement_allowlist.rs, sdlc/planning/architecture.md, tests/cases/article/get/card.yaml, tests/cases/trial/unknown-heading-eligibility.yaml, tests/cases/variant/get-shorthand.yaml

## Outcome

A person reading `--format md` in a terminal sees `A>T`, `G12C` and separate lines, never `&gt;`, `&lt;sup&gt;` or `&#10;`.

## Evidence

Released 1.0.0, 2026-12-21:

- `biomcp get trial NCT06887088 eligibility --format md` prints "Inclusion Criteria:&#10;&#10;Patients eligible…". The new quickstart shows this command.
- `biomcp get article 33123537 --format md` prints `AKT1&lt;sup&gt;low&lt;/sup&gt;`.
- A journal prints as "Cancer &amp; chemotherapy", and a newcomer test saw `chr7:g.140753336A&gt;T`.

The JSON eligibility text has real line breaks.

## Cause

`write` in `crates/biomcp/src/view/escape.rs` turns `&`, `<`, `>` and line breaks into HTML codes, so source text can't become HTML or start a heading or list.

## Decisions (PM, 2026-12-21)

- Keep that protection, but use a code only where the plain character would change the meaning. `A>T` and "Cancer & chemotherapy" stay plain. A `<` that would open a tag gets a backslash.
- In the Markdown view only, drop simple `sup`, `sub`, `i` and `b` tags. Where dropping one changes the meaning, write `^` or `_`: 10<sup>6</sup> becomes 10^6.
- Outside tables, a line break becomes a real one, and each new line is escaped at its start as the first line is now (`block_start`). In a table cell it becomes a space.
- Markdown layout may change in a 1.0.x release, because [scripts rely on JSON](../decisions/does-biomcp-keep-old-names-and-formats-working.md). JSON replies must not change.

## Keeps

Source text can never form a heading, list, table, link or HTML. JSON replies don't change.

## Proof

- Cases for the four examples above expect the plain text. They fail today.
- Hostile text with lines starting `# `, `- `, `1. `, `> `, `|`, `---`, four spaces, `<b>`, `&lt;b&gt;` and a code fence renders as plain words through a real Markdown parser, in a paragraph, a list item and a table cell.
- No saved site example should change: on 2026-12-22, none of the five that use `--format md` held a code this ticket removes (`key-list`, `qs-search-gene`, `skill-list`, `src-alphagenome`, `store-clean`). Their escaped underscores stay as they are. If your change would alter one, say which and why.
- Run the tests that cover the files you change. The landing gate runs the wide checks.

## Rulings

- Release note: add a line for 1.0.1 and leave the 1.0.0 lines word for word. December 22, 2026: the first version rewrote a 1.0.0 line, which cost one more build and one more review.
