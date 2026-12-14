# 1520 — ClinVar citations take their role from where the source places them

Status: COMPLETE.
Landed: ac7941fd632938bd82a3e00d34ac7f28485b2ec6

## Outcome

`biomcp variant assertions clinvar:48692 --source clinvar --assertion SCV000893740` (replayed) shows the ACMG 2015 guideline as a method reference and as a `cited` practice guideline, with no classification-support PubMed IDs, through the converter, the CLI and typed MCP; citations under an observation's method are kept as method references.

## Why

The BioData 1.0 second re-review (2026-12-13, rank 1, High): `crates/biomcp-adapters/src/clinvar/detail.rs` sends every citation attached directly to a submission to `classification_support`, so SCV000893740's practice guideline became support and the reply said complete; and it reads an `ObservedIn/Method` label but skips the citation under it (shown by adding PMID 31275557 under SCV000145310's observation method). The saved reply is `tests/replies/variant/round-two-population/clinvar/b25ef81d…json`.

## Decisions

- PM decision 2026-12-13, the role policy (BioData 0071): a citation inside the submission's `Classification` is `classification_support`; a citation under the assertion method or an observation method is `method`, with its label; any other citation attached to the submission is `cited`, keeping ClinVar's `Type` and `Abbrev`. CIViC evidence sources stay `classification_support`.
- Keep every ID, system and occurrence; no global deduplication by ID, so an ID cited as support and also as a method keeps both entries.

## Keeps

The review's positive controls: SCV000605739 keeps five support PMIDs and method 24033266; SCV002025914 keeps the DOI three times with method 25741868 out of support; SCV000145310 keeps all three observations; the synthetic CIViC case keeps ASCO and `SYNTH-10802`.

## Proof

SCV000893740 replayed through converter, CLI and typed MCP with zero support PMIDs; SCV000301436's `general` citation is `cited`; a synthetic citation under an observation method survives as `method`; the controls above unchanged. Schema re-cut, the fast check.

## Depends on

BioData 0071.

## Report

The combined job `m5:1195` reproduced the extra support PMID on the pre-change converter. With BioData 0071 pinned at `4fb9a7a`, all 80 converter tests and 20 focused replay cases passed, including the CLI and typed MCP guideline replies and the ClinVar and CIViC controls. The job re-cut the 327-schema baseline, regenerated the reference documentation, and passed `make docs-check`.

The fast check `m5:1196` reached the structural test and stopped at the converter file's line limit. The synthetic observation archive now lives in an XML fixture, with the same converter call and expectations. The focused recheck covers the structural rule and converter tests on the corrected tip.
