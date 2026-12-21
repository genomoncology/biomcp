# 1301 — gene-protein-variant-drug-limits-stated

Status: WITHDRAWN. superseded by 1299

Milestone: 10

## Outcome

Gene, protein, variant, pgx and drug replies state their fixed limits: STRING's 25-partner cap, ClinGen actionability left out of a multi-gene `get gene` and a missing dosage-evidence block, Evidence Repository records with no allele ID, WHO prequalification's vaccine scope, what an OncoKB key would add, Open Targets and WHO Essential Medicines limits, cBioPortal CNA scope, DDInter's data date.

## Why

Finding F22 and the step 1, 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Whether a multi-gene panel may omit actionability is a clinical question left listed; this ticket states the omission.

## Evidence

- STRING caps partners at 25, unstated.
- `get gene ACVRL1 ENG clingen` omits actionability (help's own five-gene example too); `get gene CASK clingen` has no dosage evidence block, unstated.
- Evidence Repository records with no allele ID are silent.
- `search drug measles --source who-pq` (vaccine scope).
- OncoKB with no key: `get variant NC_000007.13:g.140453136A>T oncokb --build GRCh37` is `partial`, skipped, and no reply lists what a key would add.
- Open Targets, WHO EML limits; `get study lgg_tcga_pan_can_atlas_2018 cna --gene CDKN2A`; DDInter's data date.

## Proof

- Proof: Outside-in cases on recorded replies for each item.

## Starts from

- Starts from: the routes named in Evidence and their adapters.

## Keeps

- Keeps: Data returned.

## Defers

- Defers: nothing.

## Changes

- Changes: the named adapters and sections, matching cases.
