# 1594 — Normalize Ensembl transcripts

Status: COMPLETE.
Landed: 2ba7fd453eb02313ff7bc2d94bbad2b5decd67c7

## Outcome

`variant normalize` accepts Ensembl transcripts through VariantValidator and explains a missing or wrong version.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- Case `met-ex14-isoform`: `variant normalize --source variantvalidator --hgvs 'ENST00000397752.8:c.3028G>A' --build GRCh38` fails with "not in the RefSeq data set". BioMCP always calls the RefSeq endpoint. VariantValidator's `/variantvalidator_ensembl/` endpoint resolves the same variant.
- An Ensembl ID with no version is refused with advice about gene names. ClinGen Allele Registry's "Unknown reference" is reported as `unavailable` with a retry that cannot help.

## Starts from

- `VALIDATE` in `crates/biomcp-adapters/src/variantvalidator/mod.rs`.

## Decisions

- PM decision 2026-12-19: choose the endpoint from the transcript prefix. ENST goes to the Ensembl endpoint.
- A missing version asks for one, and lists the versions when the source gives them.
- An unknown reference is a refusal of the input, not an outage, and offers no retry.

## Proof

- Cases for a RefSeq transcript, an Ensembl transcript, a wrong version, no version, and an unknown reference from the Allele Registry.

## Defers

- Converting between RefSeq and Ensembl transcripts.
