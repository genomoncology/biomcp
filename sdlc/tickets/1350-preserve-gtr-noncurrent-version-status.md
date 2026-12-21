# 1350 — preserve-gtr-noncurrent-version-status

Status: COMPLETE.
Landed: 807428f8ae0321966cc531135831f08a0ac32787

Milestone: 10

## Outcome

An exact GTR diagnostic-test lookup describes `now_current=0` as non-current. Claim that a newer version exists only when the API supplies that evidence.

## Why

The exact-version reply currently calls every such record “superseded”. Both the held and live GTR version exports list GTR000004062.1 with a deletion date of 2021-07-01 and GTR000004822.1 with a deletion date of 2015-12-31. Each accession has just one version in the export. [GTR version data](https://ftp.ncbi.nlm.nih.gov/pub/GTR/data/test_version.gz) · [GTR FAQ](https://www.ncbi.nlm.nih.gov/gtr/docs/faq/).

## Proof

- Proof: replay an exact version with a deletion date, `now_current=0` and no successor in its source records. Check the status field and source notice through the CLI and MCP. Keep a known historical version with a real successor and a current version as controls. Show the old wording fails the deleted-only case.

## Starts from

- Starts from: `crates/biomcp-query/src/diagnostic/get.rs` emits the notice; `crates/biomcp-types/src/response/diagnostic.rs` describes the native flag. The GTR FAQ distinguishes removing a test from updating it.

## Keeps

- Keeps: exact accession and version, the native status and date when supplied, and the current scope of GTR search.

## Defers

- Defers: deriving reasons for removal or asserting an unreported replacement.

## Changes

- Changes: the source notice and focused GTR cases. [API fidelity decision](../decisions/2026-12-01-review-answers-against-source-apis.md).
