# 1639 — Cell line search shows the line you named first

Status: OPEN.

Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.

## Outcome

Searching for a cell line by its own name shows that line first.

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

## Decisions (PM, 2026-12-21)

- On the first page of a name search, make at most two small extra requests, the two forms above. A returned line counts only if its own name or a listed synonym equals the typed text, ignoring case.
- Such a line comes first, marked as an exact name match, on top of the page's usual rows and never twice on the page. Several matches are all shown.
- Later pages, the total and the offsets stay the source's. The line may appear again at its place there.
- If an extra request fails, the search still answers and says the exact name could not be checked.
- This narrows the PM ruling in ticket 0726 that "the default order stays the source's". That ruling follows [no text heuristics](../decisions/2026-10-24-no-text-heuristics.md), which bars guessed ranking. An exact match on a name the source lists is not a guess, and drug search already puts exact names first (1108).
- `get cell-line NAME` still refuses names.

## Keeps

Searches by accession, and searches with only filters, send the same requests as today.

## Proof

- Recorded cases for HeLa, MCF-7, A549, HEK293 and HeLa S3 (itself a derived line) show the named line first. The first four fail today.
- A name that matches no line exactly gives today's rows.
- A second page holds the same rows as today.
- A failed extra request leaves the rows and says so.
