# 1639 — Cell line search leads to the line you named

Status: WITHDRAWN.

Reason: Moved to sdlc/ideas.md. Ian paused it on December 23, 2026; no outside report. The work stays on its branch.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because a search for HeLa shows 25 other lines and never says how to reach HeLa.
Reported by: The test runs Ian commissioned, sent on December 21, 2026, and checked again on the released 1.0.0.
Found in: 1.0.0.
Files: crates/biomcp-query/src/cell_line/mod.rs, crates/biomcp/src/grammar/recovery.rs, crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, tests/cases/cell-line/name-recovery.yaml, tests/cases/cell-line/derived-lines.yaml, release/notes.md

## Outcome

Someone who searches for a cell line by name reaches that line in one more step, and is told that the first results are lines derived from it.

## Evidence

Released 1.0.0 (commit e543b6b78), 2026-12-21. The code is the same on main bc81c1987.

`biomcp search cell-line HeLa --limit 25` starts with HeLa Kyoto, HeLa E and HeLa Ohio. HeLa itself (CVCL_0030) is not among the 25, which is the most one page can hold. Where the named line falls in Cellosaurus's own order for the search BioMCP sends:

| Search | The line itself | Position |
| --- | --- | --- |
| HeLa | CVCL_0030 | 198 of 2,355 |
| MCF-7 | CVCL_0031 | 102 of 698 |
| A549 | CVCL_0023, named A-549 | 48 of 1,923 |
| HEK293 | CVCL_0045 | 1,662 of 1,678 |

`next` offers only the lines on the page, so an agent that follows it reads a derived line's record as if it were the parent's. `--exclude-derived` returns exactly the right line for all four, but nothing in the reply says so. `get cell-line HeLa` is refused and sends the caller to this same search.

## Cause

`search_query` in `crates/biomcp-adapters/src/cellosaurus/mod.rs` sends `idsy:"HeLa"`, which matches names and synonyms, and `search` in `crates/biomcp-query/src/cell_line/mod.rs` keeps the source's order.

## Source facts, checked live 2026-12-21

- `id:"HeLa"`, `id:"MCF-7"`, `id:"HEK293"` and `id:"HeLa S3"` each return the line of that exact name first.
- `id:"A549"` misses A-549, because A549 is only a synonym. `idsy:"A549" AND NOT hi:*` returns A-549 alone.
- Joining the two into one query with OR doesn't work: the exact line is no longer reliably near the top.

## Decisions (2026-12-21)

- Keep the source's order and send no extra requests. [No text heuristics](../decisions/does-biomcp-guess-meaning-from-text.md) bars query rewriting, altered retries and rerankers, and the ruling in ticket 0726 follows it. An earlier draft of this ticket added two searches and moved a line to the top; that is out.
- A name search whose results include derived lines says so in one plain sentence: how many lines matched, that derived lines are included, and that `--exclude-derived` shows only original lines.
- The first `next` step is the same search with `--exclude-derived`. **Its `kind` is `configure`,** never `disambiguate`, so a program that takes the first `disambiguate` step still gets a cell line. The other steps follow it, unchanged and in today's order.
- `get cell-line NAME` still refuses names, and its message points to the search with `--exclude-derived`.

## Keeps

Searches by accession, searches with only filters, searches already using `--exclude-derived`, and every row and total.

## Proof

- Recorded cases for HeLa, MCF-7, A549 and HEK293: the first `next` step, run as printed, returns the line itself first. They fail today.
- In those cases the new step has kind `configure`, and the steps after it equal today's `next`.
- A search with no derived lines in its results, and one already using `--exclude-derived`, give today's reply.
- The number of requests to the source doesn't change.
