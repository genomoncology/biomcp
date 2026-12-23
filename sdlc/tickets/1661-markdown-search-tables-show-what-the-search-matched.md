# 1661 — Markdown search tables show what the search matched

Status: OPEN.

Worth: B, because someone reading a search in the terminal misses the sentence the search found, or reads another transcript's change as the variant's own. JSON replies are right.

Reported by: the adversarial review of 1.0.1 on December 22, 2026, findings 2, 3 and 4. All three were reproduced the same day on 1e9005028, whose Markdown view is the one in 1.0.1.

Files: `crates/biomcp/src/view/search.rs`, `crates/biomcp/src/view/table.rs`, `crates/biomcp/src/view/tests.rs`, `tests/cases/`, `site/` and `docs/` examples that show a search table, `release/notes.md`

Milestone: the release after 1.0.1. Do not land it before 1.0.1 is published.

## Outcome

With `--format md`, a search table shows what the search matched, and a list in a cell can't be misread.

- `search article 'BRAF V600E resistance to vemurafenib' --source litsense --limit 2` shows the sentence found for each paper. 1.0.0 printed it; 1.0.1 lists "Section, Text" under "Fields left out".
- `search variant --gene CDKN2A --protein 'R80*' --limit 3` shows only `p.Arg80\*` and its coding change for chr9:g.21971121G>A. Today the row also shows p.Pro94Leu, the change in a transcript that did not match.
- `search trial --variant "KRAS G12C" --limit 5` shows NCT03948763's conditions so that a reader can count them. Today "Neoplasms, Carcinoma, Non-Small-Cell Lung, Pancreatic Neoplasms (4 in all)" looks like four conditions and is three.

PM decision, December 22, 2026:

- The article table gets a column `Sentence` from `sentence/text`, right after `Title`. It shows only when a row has one, like the other columns.
- When any transcript of a variant row is marked `matched`, the change columns show the matched transcripts only. When none is marked, they show all, as now. "Fields left out" says that other transcripts' changes were left out.
- Several values in one cell are joined with `; ` in every search table. "(4 in all)" stays.

## Starts from

`SEARCHES` in `view/search.rs` holds the columns. `cells`, `parts` and `write` in `view/table.rs` gather and join them.

## Keeps

JSON and MCP replies, the eight-column limit, the order of the other columns, and which fields are named as left out.

## Proof

- Cases on the replies above fail on main and pass here. The expected values come from the source's own reply, not from BioMCP's JSON.
- Every search table in the case suite is read once for a joined list whose values hold a comma, and the ticket lists what changed.

## Defers

Nothing.
