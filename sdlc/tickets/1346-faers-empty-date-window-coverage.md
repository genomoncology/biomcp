# 1346 — faers-empty-date-window-coverage

Status: COMPLETE.
Landed: d9a0c756f57e0ccf0d69d3286d681cc0badd168e

Milestone: 10

## Outcome

A date-bounded FAERS search that finds zero reports explains when the source data cannot establish a zero across the full requested period. Use source-provided coverage information when available. When coverage is unknown, say so without inventing a last-covered date.

## Why

In the recorded October 2026 search for pembrolizumab and myocarditis, openFDA returns a native no-match 404 with no date metadata. The ungrouped search reports a complete zero for October 1–31. The grouped result for the same terms carries a source update date of October 28, marks the October bucket partial and omits later months. A reader using the ungrouped search could treat the entire month as observed.

## Proof

- Proof: replay steps 12 and 13 of the received-counts case. Check that the ordinary CLI and its typed equivalent distinguish zero reports received from established coverage of the requested dates. Include the existing legitimate no-match behavior outside the coverage ambiguity. Preserve the provider's stated last-update date where one is present.

## Starts from

- Starts from: the October no-match exchange beginning `6876347591cf` and the aggregate exchange beginning `497d12226678` under the received-counts replay. Compare both through the same build. Check what the publisher actually supplies before adding any request.

## Keeps

- Keeps: native no-match and operational source failure remain distinct. Retain counts, existing grouping semantics and clear data provenance.

## Changes

- Changes: `crates/biomcp-adapters/src/faers/search.rs`, the adverse-event result mapper, `tests/cases/adverse-event/received-counts.yaml`.
