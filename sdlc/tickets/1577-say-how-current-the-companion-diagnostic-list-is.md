# 1577 — Say how current the companion diagnostic list is

Status: OPEN.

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
