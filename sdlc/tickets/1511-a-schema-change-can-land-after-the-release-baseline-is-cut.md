# 1511 — A schema change can land after the release baseline is cut

Status: COMPLETE.
Landed: 29ce31af152387eb2407fa259e0a16732cfbc442

## Outcome

A ticket that changes a schema after the release baseline is cut can land: it re-cuts the baseline on its branch, and after the squash landing `make schema-release-exact` passes on main with the new schemas.

## Why

The 1.0.0 baseline is cut (main fea1e18). From then on the landing gate runs the exact comparison, which needs the baseline's source commit to be an ancestor of HEAD and the generated schemas to equal the baseline. A ticket's own commits are squashed at landing, so a cut naming the ticket's tip never becomes an ancestor, and the schema changes the [vocabulary decision](../decisions/2026-12-13-unknown-publisher-vocabulary-values-are-kept-as-text.md) needs cannot land.

## Starts from

`scripts/schema_release.py` (`cut`, `released_here`, `exact`, `compare`), the `schema-baseline-cut` target in `Makefile`, `release/qualification.md` (the cut row).

## Decisions

- PM decision 2026-12-13: a re-cut is allowed only when the baseline already names the workspace version. It first runs the comparison of the branch's generated schemas with the current baseline and the branch's reviews in `release/schema-reviews.json` (so a major bump still needs its review), then writes the baseline naming the branch's merge base with `origin/main` as its source commit, records that it is a re-cut, and empties the reviews.
- The first cut of a version keeps today's rule: the named main commit's schemas equal the working tree's.
- No check is loosened: the exact comparison after landing is unchanged.

## Keeps

The exact comparison, the cut's refusal without a source commit, the stray-file test, the tag workflow's exact run.

## Proof

Python tests in the existing schema release test file: a re-cut on a branch whose schemas changed passes the comparison, writes a baseline naming the merge base, and a simulated squash onto that base passes `exact`; a re-cut whose schema change bumps a major with no review refuses; a re-cut while the baseline names an older version refuses. Then `make docs-check` and the fast check.

## Defers

Nothing.
