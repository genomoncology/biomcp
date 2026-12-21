# 1274 — variant-step-carries-build

Status: COMPLETE.
Landed: a9666cecd3a2ac26fa7bdda457a5b51b7d84f08f

Milestone: 10

## Outcome

A next step that searches MyVariant.info for a variant candidate (`search variant --query '_id:…' --source myvariant`) carries the reply's assembly as `--build`, so following it finds the record.

## Why

Finding F13 (first part) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): the step searches the hg19 index for a GRCh38 ID and finds 0.

## Evidence

- `biomcp get variant rs35054928` offers `search variant --query '_id:"chr10\:g.121580919del"' --source myvariant`; with no `--build`, MyVariant.info uses hg19: 0 rows for one reviewer, a timeout for the lead; with `--build GRCh38` it finds the record (j50375).
- Cause: `VariantSearch::source_record` (`crates/biomcp-types/src/query/variant_search.rs`) sets no build.
- The other two F13 items are separate: the dropped PubMed step is non-blocking and not ticketed here; EMA veterinary IDs are ticket 1281.

## Proof

- Proof: Outside-in case on recorded replies that follows the offered step and finds the record.

## Starts from

- Starts from: `crates/biomcp-types/src/query/variant_search.rs` (`source_record`), `crates/biomcp-query/src/variant/identity.rs`.

## Keeps

- Keeps: Steps that already name a build.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-types/src/query/variant_search.rs`, variant cases.
