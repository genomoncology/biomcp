# 1577 — Say how current the companion diagnostic list is

Status: COMPLETE.
Landed: 2bd0d8a93bcda39e496dfdf685754e540126c38a

## Outcome

Every reply from FDA's companion diagnostic list says when BioMCP's copy was taken and the newest date in it, above all when nothing matches.

## Why

In a blind question run on 2026-12-18 an agent told a tumor board that no companion test exists for taletrectinib. FDA had added one on 2026-12-14 (P170019); the local copy's newest row was 2026-12-02. `search diagnostic --source fda-cdx --biomarker ROS1 --fresh` on dc7a0b3e9 returns `complete` with no copy date, and `--fresh` does not say that it left the copy alone. FDA PMA replies already carry a publisher date.

## Starts from

- `crates/biomcp-adapters/src/fda_cdx/`, its bundle, and the dated notices used by `fda-pma` and openFDA labels.

## Decisions

- PM decision 2026-12-18: add a notice with the copy's date and the newest row date. On an empty result it also says a newer approval may be missing and gives `biomcp sync fda-cdx`. On the hosted service, where a user cannot sync, leave that command out.
- With `--fresh`, refresh the copy if that fits the existing time limit for bundles. Otherwise say the copy was not refreshed.
- Use one shared notice so other bundle sources can adopt it. Adopt it for `purple-book` in this ticket; list the others in the report.

## Keeps

- Offline use never touches the network.

## Proof

- Cases for a match, an empty result, `--fresh` and `--offline`.

## Defers

- Refresh schedules on the hosted service.

## Report

### Reproduced causes

- Confirmed: `crates/biomcp-query/src/diagnostic/companion.rs` opened its `fda-cdx` leg without `.fresh(cx.fresh)` and read through `leg.stored_set_rows`, which never refreshes an existing stored copy on `--fresh` and emitted no copy-date or newest-row-date notice.
- Confirmed: `fda_cdx::search` used `Find::Exact(KeyKind::Id, ...)` for `--device-id` lookups without `--drug-application`, so computing the newest row date across the copy required reading all ~244 rows (`Find::Exact(KeyKind::Band, "all")`).
- Confirmed: `purple-book` already emitted a snapshot notice, but always included `biomcp sync purple-book --file PATH` on empty results even on the hosted service, and did not report that `--fresh` left the copy unrefreshed.

### What changed

- Added shared `BundleNotice`, `BundleCopy`, `CopyRowDate`, `BundleUpdate`, and `Unrefreshed` plus `Leg::bundle_notice` and `Leg::format_bundle_notice` in `crates/biomcp-fetch/src/data_age.rs` (re-exported from `biomcp-fetch`). `Leg::bundle_notice` replaces any generic hosted copy-date notice so hosted replies do not duplicate it, and omits local sync commands when `hosted` is true.
- Added `Leg::stored_set_rows_refreshing` in `crates/biomcp-fetch/src/bundle/set.rs`: when `--fresh` is requested in live/replay/record mode on an existing copy, refreshes once per leg within the leg's existing bundle deadline and `auto_sync_max_bytes`; on timeout or failure, keeps the retained copy, marks the source stale (`partial`), and reports why it was not refreshed. `--offline` never touches the network and reports `Unrefreshed::Offline`.
- Updated `fda-cdx` (`crates/biomcp-adapters/src/fda_cdx/bundle.rs`, `search.rs`, `crates/biomcp-query/src/diagnostic/companion.rs`) to compute `newest_date` over the whole copy and emit the shared notice on every reply (match, empty local with `biomcp sync fda-cdx`, empty hosted without sync command, `--fresh`, `--offline`).
- Adopted `BundleNotice` in `purple-book` (`crates/biomcp-adapters/src/purple_book/read.rs`, `crates/biomcp-query/src/drug/purple_book.rs`), preserving existing local messages while omitting `biomcp sync purple-book --file PATH` in hosted mode and stating the copy was not refreshed on `--fresh`.
- Added outside-in proof cases in `crates/biomcp/tests/runner/diagnostic_cdx.rs` and `crates/biomcp/tests/runner/purple_book.rs`, unit tests in `crates/biomcp-fetch/tests/record/data_age.rs`, and adjusted `tests/cases/diagnostic/reach/native-cdx.yaml` step 3 `max_bytes` from 14,566 to 14,700 for the ~111-byte copy-currency notice.

### Other bundle sources that can adopt `BundleNotice`

Remaining declared bundle sources (13 sources, 15 bundles):

- `hgnc` (`Source::Hgnc`: complete + withdrawn)
- `clingen` (`Source::ClinGen`: validity, dosage, regions, gene-dosage, actionability)
- `gencc` (`Source::Gencc`: submissions)
- `wikipathways` (`Source::WikiPathways`: catalogs)
- `cbioportal-studies` (`Source::Cbioportal`: study catalog)
- `ema` (`Source::Ema`: medicines + referrals)
- `ddinter` (`Source::Ddinter`: drug-drug interaction pairs)
- `who-pq` (`Source::WhoPq`: finished pharmaceutical products)
- `gtr` (`Source::Gtr`: test catalog)
- `who-ivd` (`Source::WhoIvd`: prequalified IVDs)
- `orphadata` (`Source::Orphadata`: prevalence/epidemiology + `orphadata-xrefs`)
- `gnomad-constraint-v4.0` and `gnomad-constraint-v4.1` (`Source::Gnomad`)
- `fda-safety-signals` (`Source::FdaSafetySignals`: quarterly HTML archive)

### Deferred

- Refresh schedules on the hosted service (per ticket `## Defers`).
- Adopting `BundleNotice` across the remaining 13 bundle sources listed above.
