# 1633 — Markdown replies put the answer first in readable tables

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer met repeated column names and raw JSON in cells.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 4.
Found in: 1.0.0.
Files: crates/biomcp/src/view/mod.rs, crates/biomcp/src/view/hints.rs, crates/biomcp/src/view/article.rs, crates/biomcp/src/key_order.rs, tests/cases/pathway/markdown.yaml, tests/cases/local/markdown-answer-first.yaml, release/notes.md
After: 1630
Depends on: 1630

## Outcome

`--format md` opens with the answer, and each table column has its own clear name and plain values.

## Evidence

Released 1.0.0, 2026-12-21, `biomcp search trial --condition melanoma --status recruiting --limit 3 --format md`:

- The reply opens with "Next" and a long paging command, then Page and Query. The first trial is about 40 lines down.
- The table has 18 columns. Items, Total, Date and Kind each appear twice, because only the last part of a nested name is shown.
- Cells hold JSON, such as `["Nivolumab","Relatlimab"]`.

`markdown` in `crates/biomcp/src/view/mod.rs` follows the JSON's sorted keys (`key_order::sorted`), so other replies share the order.

## Decisions (PM, 2026-12-21)

- Order: an error, or a status that is not complete; then result, problems, sources, page, next, query. JSON order doesn't change.
- A repeated column name takes its parent's name: "Conditions", "Interventions", "Start date". Where a list has its own total, show the total only when it is larger than the list shown: "Nivolumab, Relatlimab, Ipilimumab (4 in all)".
- Lists in cells are joined with commas. Dates show the date, with "estimated" when the source says so.
- Search tables show at most eight columns, starting with the record's ID and title. One line under the table names the fields left out, so nothing disappears silently.
- JSON stays the default output ([decision](../decisions/what-does-a-command-print.md)).
- Markdown layout may change in a 1.0.x release, because [scripts rely on JSON](../decisions/does-biomcp-keep-old-names-and-formats-working.md). JSON replies must not change.

## Starts from

`crates/biomcp/src/view/mod.rs` (`markdown`, `table`, `leaf_paths`, `label`), `view/hints.rs`, `view/article.rs`, `crates/biomcp/src/key_order.rs`.

## Keeps

Markdown shows nothing the JSON lacks. Partial results and source failures stay visible. MCP replies don't change.

## Proof

- Recorded cases for trial, article, variant, gene and drug searches: the first record appears within ten lines, no column name repeats, and no cell starts with `[` or `{`. The trial case fails all three today.
- A partial reply states that it is partial before its results.
- Re-record the site examples this changes, and list them.
