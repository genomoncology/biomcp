# 1297 — gene-card-pathways-page-step

Status: COMPLETE.
Landed: 0616d59b0a2301370c080e91e442630b79f884a0

Milestone: 10

## Outcome

`get gene <symbol> pathways` that shows a page of a longer list offers a next step to the rest.

## Why

Finding F21 (gene card and pathway search) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `get gene UBC pathways` shows 25 of 205 with no step to the rest.

## Proof

- Proof: Outside-in case on recorded replies: the UBC section offers a page step, and following it returns the next page.

## Starts from

- Starts from: the gene pathways section in `crates/biomcp-query/src/gene/sections/`.

## Keeps

- Keeps: Section limits unchanged.

## Defers

- Defers: nothing.

## Changes

- Changes: gene pathways section, gene cases.
