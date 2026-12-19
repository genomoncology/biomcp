# 1591 — Show hemizygote counts and combined totals for a variant

Status: COMPLETE.
Landed: 58819e2e9671936a86d40b841aeda81253fd6d4c

## Outcome

Variant population replies give hemizygote counts and combined exome and genome totals, so X-linked questions need one call.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `variant population X-101398432-C-A --build GRCh38 --detail` returns no hemizygote count. gnomAD returns `joint.hemizygote_count` 1531 for the same variant in one request. In case `gla-fabry-amenable` agents added exome and genome XY rows by hand over several calls and two 200-row pages.
- The 2026-11-02 coverage plan recommended hemizygotes; homozygotes and joint totals landed and hemizygotes did not.

## Starts from

- `crates/biomcp-adapters/src/gnomad/variant.rs` and `sdlc/planning/coverage-gaps-2026-11-02.md`.

## Decisions

- PM decision 2026-12-19: show the hemizygote total in the short reply when the source gives it, and in each ancestry group, including the joint groups, with `--detail`.
- Put joint groups first, then exome and genome.
- If a shared BioData type lacks the field, ask the PM before changing the BioData pin.

## Proof

- Cases for an X-linked variant, an autosomal variant, and one seen only in genomes.

## Defers

- gnomAD v2 counts.
