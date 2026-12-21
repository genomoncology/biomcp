# 1309 — split-adapter-files-at-limit

Status: COMPLETE.
Landed: 003a5d5be87015940eef705fce4e6385d626c1a3

Milestone: 10

Depends on: 1264
Depends on: 1283
Depends on: 1292

## Outcome

Adapter files at or within 15 lines of the 300-line limit are split so each has room, and `ctgov/detail.rs` is split so its limit exception is removed.

From 1310: The eight files at exactly 600 lines and the 25 functions at exactly the 80-line limit are split so each has room.

## Why

Finding F24 (files at their limits) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Never raise a size, line or catalog limit to fit the fix; split code instead.

From 1310: Finding F24 (files at their limits) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Never raise a size, line or catalog limit to fit the fix; split code instead.

## Evidence

- Three adapter files sit at exactly 300 lines (`fda_dsc/read.rs`, `clinvar/map.rs`, `civic/variant.rs`); 16 more are within 15 lines, among them `clingen/raw.rs`, `clinvar/search.rs`, `civic/variant_map.rs`. `ctgov/detail.rs` is over its limit by exception.
- Order: land after the tickets that edit these files (1264, 1283, 1292) so splits don't collide.
- (1310) Eight files at exactly 600 lines; 25 functions at exactly 80 lines (list them with the repo's line checks). The typed catalog is at 187,745 of 196,608 bytes: note it in the ticket; do not raise it.
- (1310) Land late, after the blocking and source tickets, so splits don't collide.
- Merged from 1310 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: The adapter line audit passes with the exception removed and no file within 15 lines of the limit; behaviour unchanged (all cases pass).
- Proof: (1310) Mechanical gates pass with every listed file and function below its limit; all cases pass.

## Starts from

- Starts from: the adapter audit config and the named files.; (1310) the repo's file and function line checks.

## Keeps

- Keeps: Behaviour.; (1310) Behaviour.

## Defers

- Defers: nothing.

## Changes

- Changes: the named adapter files, the audit config.; (1310) the listed files.
