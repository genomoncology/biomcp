# 1289 — litvar-step-keeps-pubmed

Status: WITHDRAWN. superseded by 1287

Milestone: 10

## Outcome

`search article --gene G --variant V --source pubmed,litvar` returns PubMed's rows beside LitVar's candidates; a step BioMCP offers never drops a source the caller already had results from.

## Why

Finding F13 (second part) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `search article --gene EGFR --variant c.2235_2249del` returns PubMed's 6 papers and offers `--source pubmed,litvar`; that step returns `partial`, 0 items and three LitVar candidates, with no PubMed row (j50379). Smallest fix: run the other requested sources beside the LitVar candidates.

## Proof

- Proof: Outside-in case on recorded replies that follows the offered step and gets PubMed's rows plus the LitVar candidates.

## Starts from

- Starts from: the article search fan-out in `crates/biomcp-query/src/article/`.

## Keeps

- Keeps: LitVar candidate handling.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/article/`, article cases.
