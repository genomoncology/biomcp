# 1528 — Date 1.0.0 release metadata and cut final schema baseline

Status: COMPLETE.
Landed: 395fbd212b98ed26321bcc8d1b62dbc33fb41fbb

## Outcome

`CHANGELOG.md` and `CITATION.cff` carry the matching 1.0.0 release date (`2026-12-15`) required by `release/workflow.py`, and `release/schema-baseline.json` + `release/schema-baseline.tar.gz` are cleanly cut via `make schema-baseline-cut` from the landed `origin/main` commit so the landed result of this ticket is ready to freeze as the immutable `MAIN_REVISION` for BioMCP 1.0.0 qualification.

## Why

`release/qualification.md` and `docs/development.md` require dating `CHANGELOG.md` (`## 1.0.0 (YYYY-MM-DD)`) and `CITATION.cff` (`date-released: 'YYYY-MM-DD'`) and cutting the final release schema baseline from landed `origin/main` before selecting `MAIN_REVISION`, because the tag workflow refuses an undated commit and dating or cutting afterward would create a new unqualified commit.

## Decisions

- PM decision (2026-12-14): Set the matching release date to `2026-12-15` in `CHANGELOG.md` (`## 1.0.0 (2026-12-15)`) and `CITATION.cff` (`date-released: '2026-12-15'`).
- PM decision (2026-12-14): Run `make schema-baseline-cut SOURCE_COMMIT="$(git rev-parse origin/main)"` from a clean branch at `origin/main` (after `1527` has landed) so `release/schema-baseline.json` records that landed commit as `source_commit` (with no `recut_from` field) and `release/schema-reviews.json` stays `{}`.
- PM decision (2026-12-14): Keep the bundled FDA Purple Book seed (`October 2026`) unchanged because FDA's download endpoint requires manual browser download; do not scrape or alter `seed.csv` here.

## Starts from

- `CHANGELOG.md`
- `CITATION.cff`
- `release/schema-baseline.json`, `release/schema-baseline.tar.gz`, `release/schema-reviews.json`
- `release/workflow.py` (`release_date`)

## Keeps

All Rust code, checked-in schemas (`crates/biomcp-types/schemas/`), website pages, examples, and public-text hygiene unchanged.

## Proof

1. `python3 -c "from pathlib import Path; from release.workflow import release_date; print(release_date(Path('.'), '1.0.0'))"` prints `2026-12-15`.
2. `make schema-release-exact` passes with all 327 schemas matching byte-for-byte, `release/schema-baseline.json` has `source_commit` equal to `origin/main` (and no `recut_from`), and `release/schema-reviews.json` is `{}`.
3. `scripts/check_docs.py` (including `internal_names`) passes.
4. `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

All 1.0 qualification runs (full suite, nightly live check, Linux stress, mutation testing, five-platform packaging, six Terra persona runs, and fresh adversarial review) run on the landed commit of this ticket (`MAIN_REVISION`).
