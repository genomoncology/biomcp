# 1382 — mappers-account-for-remaining-sources

Status: COMPLETE.
Landed: b92e99d0f6643b737aec0b85d405d0f3e8df3d7f

Milestone: 10

## Outcome

The rule from [mappers-account-for-every-member](1373-mappers-account-for-every-member.md) holds on the routes that ticket's first handoff left: every native member a mapper was asked to map is admitted, refused and named, or kept as a literal unmapped value, and refusals reach the final status. It uses the same mechanism that ticket added, not a parallel one.

1. AlphaGenome scoring: a refused native track or gene position reaches the final status.
2. `get phenotype HP:… ancestors` (OLS), `author papers ORCID`, `article citation-evidence` (Semantic Scholar contexts), `get drug CHEMBL… targets --source opentargets` and `search grant` (RePORTER rows with an invalid project number): totals count refused members instead of only survivors.
3. `get article` (PubMed): an `ErratumFor` correction, and other unrecognized relation types, keep the raw relation and the linked ID instead of vanishing.
4. FDA HTML readers: a skipped index row in FDA safety communications, a changed quarter link in the safety-signals archive, and tables after the first matching one in withdrawn approvals and safety signals are counted as lost, not silently dropped.

## Why

These are items 4–7 of 1373, which the analysis marks as blocking 1.0. 1373 landed items 1–3 and the shared mechanism, and split these off to keep one handoff reviewable. The evidence and witnesses are in 1373 and in the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md).

## Proof

- Proof: the 1373 regression witnesses for these routes (OLS ancestors 6 of 7, Semantic Scholar contexts 5 of 6, PubMed `ErratumFor` 40635220), rerun on current main before the fix, plus one witness each for AlphaGenome, ORCID, Open Targets, RePORTER and the FDA HTML readers.
- Proof: outside-in CLI and typed-MCP cases for each item, each paired with a clean case where an optional field is legitimately absent and status stays complete.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Starts from

- Starts from: the "Starts from" lines of 1373 for these routes, and the mechanism 1373 landed.

## Keeps

- Keeps: everything 1373 keeps.

## Changes

- Changes: the adapters and queries for these routes, and their cases.

## Review notes from 1373

- VariantValidator adds refused records to a count of mapping fields (`crates/biomcp-adapters/src/variantvalidator/normalization.rs:34,51`). A real record holds several mapping fields, so one refused record can understate the total. Count records and fields consistently, with a recorded multi-field case.
- A wholly malformed list (the entire HPA nTPM map, or a whole Mutalyzer group) is still only a field-level problem. Treat it as refusing every member it held.
