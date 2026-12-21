# 1299 — article-grant-author-limits-stated

Status: COMPLETE.
Landed: 5a2e5d47acc9e622198e4ec56526273079437c39

Milestone: 10

Depends on: 1270

## Outcome

Article, grant and author replies state their fixed limits: LitSense's top-100 cap (with `truncated` true when it applies), grants that are not NIH-funded, that `get article` resolves DOIs through PubMed and Europe PMC, LitVar's search limit, ORCID's record limits; PubMed search rows keep season and month-range dates as `get` does.

From 1300: Adverse-event and device replies state their fixed choices: MAUDE matches the generic device name only (a notice when a brand name may undercount), FAERS and recall sort order, a superseded GTR test version warns, FDA withdrawn accelerated approvals states its limits.

From 1301: Gene, protein, variant, pgx and drug replies state their fixed limits: STRING's 25-partner cap, ClinGen actionability left out of a multi-gene `get gene` and a missing dosage-evidence block, Evidence Repository records with no allele ID, WHO prequalification's vaccine scope, what an OncoKB key would add, Open Targets and WHO Essential Medicines limits, cBioPortal CNA scope, DDInter's data date.

## Why

Findings F22 and F25 (PubMed dates) and the step 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1300: Finding F22 and the step 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1301: Finding F22 and the step 1, 5 and 8 grades of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Whether a multi-gene panel may omit actionability is a clinical question left listed; this ticket states the omission.

## Evidence

- `search article --source litsense --gene NF2` reports the top-100 cap as a total with `truncated: false`.
- Grants are described as NIH-funded though 4.6% are other agencies'.
- PubMed DOI resolution is stated nowhere (ticket 1270 adds Europe PMC; state the result).
- `search article --source litvar --variant V600E`; `get author 0000-0002-1825-0097` (limits not stated).
- PubMed season and month-range dates are dropped from search rows and kept by `get` (PMID 2081192).
- (1300) MAUDE matches the generic device name only; a brand name undercounts with no notice.
- (1300) FAERS and recall sort order are unstated.
- (1300) `get diagnostic GTR000500162.6 --source gtr` is a superseded version with no warning.
- (1300) `search drug melflufen --source fda-withdrawn-approvals` states no limits.
- (1300) FDA data only through BioMCP; never fetch FDA sites.
- (1301) STRING caps partners at 25, unstated.
- (1301) `get gene ACVRL1 ENG clingen` omits actionability (help's own five-gene example too); `get gene CASK clingen` has no dosage evidence block, unstated.
- (1301) Evidence Repository records with no allele ID are silent.
- (1301) `search drug measles --source who-pq` (vaccine scope).
- (1301) OncoKB with no key: `get variant NC_000007.13:g.140453136A>T oncokb --build GRCh37` is `partial`, skipped, and no reply lists what a key would add.
- (1301) Open Targets, WHO EML limits; `get study lgg_tcga_pan_can_atlas_2018 cna --gene CDKN2A`; DDInter's data date.
- Merged from 1300, 1301 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: Outside-in cases on recorded replies for each item.
- Proof: (1300) Outside-in cases on recorded replies for each item.
- Proof: (1301) Outside-in cases on recorded replies for each item.

## Starts from

- Starts from: the article, grant and author routes and their adapters.; (1300) the adverse-event and diagnostic routes and their adapters.; (1301) the routes named in Evidence and their adapters.

## Keeps

- Keeps: Results themselves.; (1300) Counts and rows themselves.; (1301) Data returned.

## Defers

- Defers: nothing.

## Changes

- Changes: article, grant and author adapters, matching cases.; (1300) adverse-event and diagnostic adapters, matching cases.; (1301) the named adapters and sections, matching cases.
