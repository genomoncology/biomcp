# 1517 — Assertion detail keeps each reference's role and every observation

Status: COMPLETE.
Landed: 55ed7a047faca8aec1be5bb623cd5b1b64ea2472

## Outcome

`biomcp get variant` assertion detail from ClinVar and CIViC keeps each stated reference with its role, identifier system and original ID, keeps repeated observations, and lists only classification-support PubMed IDs as statement support: SCV000605739 shows its five classification PMIDs as support and 24033266 as its method reference.

## Why

The BioData 1.0 cross-project review (2026-12-13, rank 1, High), on the saved ClinVar reply `tests/replies/variant/assertions/clinvar-kind/clinvar/548b0511bfbce9b404768064211cb0165d6c3d9b8045fa48b0e0eabcf88afee6.json`: the adapter reads PubMed IDs only under the method's AttributeSet, misses classification references, deduplicates origins, and `assertion.rs` copies the detail list into support and pairs a method name with any PMID it finds. SCV002025914's DOI and SCV000145310's three observations are lost the same way. CIViC requests source type and citation ID but returns an empty list for non-PubMed sources.

## Starts from

`crates/biomcp-adapters/src/clinvar/detail.rs`, `clinvar/map.rs`, `assertion.rs`, `civic/variant_request.rs`, `civic/claim_content.rs`; BioData 0061's reference and observation values.

## Keeps

The list view's deliberate summary (`crates/biomcp-query/src/variant/assertions.rs`); no check loosened.

## Proof

The three submissions replayed through the converter and single-assertion detail, and a case with two unrelated methods: correct IDs, roles, counts and no cross-pairing. Schema re-cut, the fast check.

## Depends on

BioData 0061.
Depends on: 1518 (the BioData 1.0 repin; build on its branch and land together)
