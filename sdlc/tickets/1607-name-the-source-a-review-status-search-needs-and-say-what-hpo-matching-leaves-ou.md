# 1607 — Name the source a review status search needs and say what HPO matching leaves out

Status: COMPLETE.
Landed: 6b8a0969e192189aa53140a2debe98d7370a6eb2

## Outcome

A variant search by gene and review status says how to make it work, and a phenotype-based disease search says what it left out.

## Why

Found while reviewing the 48-question run on 576182672 and checked on that build on 2026-12-19.
- `search variant --gene BRCA1 --review-status practice_guideline` is refused with `--gene` and `--review-status` "cannot be combined as given". They can: adding `--source clinvar` answers (CFTR returns 23). The refusal never names `--source`.
- `search disease --source hpo --phenotype HP:...` drops annotations whose frequency is zero, such as `0/12`, or HP:0040285 (excluded). `positive` in `crates/biomcp-adapters/src/hpo/release.rs` does this, and the reply does not say so. A reader cannot tell "studied and not seen" from "never reported".

## Starts from

- `invalid_combination` in `crates/biomcp-types/src/query/variant_search_validation.rs`.
- `positive` and `annotate` in `crates/biomcp-adapters/src/hpo/release.rs`.

## Decisions

- PM decision 2026-12-19: when a gene is given with a review status and no source, the refusal names `--source clinvar` and the first next step is the corrected command. Do not choose the source silently. Check whether `--condition` and `--has` with a gene have the same fault, and fix only what reproduces.
- Keep the HPO matching rule. Add one short source notice that annotations stating zero frequency or "excluded" are not counted as matches. Do not change the reply's schema for it.

## Proof

- Cases for the refused search, its corrected command, and an HPO search over a recording that holds a zero-frequency annotation, over the command line and MCP.

## Defers

- Listing the excluded annotations.
