# CIViC eligibility cohort for November 27, 2026

These TSVs retain the fields used by the eligibility census. They reconstruct the November 27 accepted evidence cohort from the December 2 nightly exports and CIViC's public acceptance events. The projection reproduces all counts in `scripts/civic_reach_floor.json`. CIViC releases its data under [CC0](https://civicdb.org/releases/licensing).

The evidence table excludes these records because their CIViC GraphQL `evidenceItem(id: …) { acceptanceEvent { createdAt } }` timestamps are after November 27. Read on December 2, 2026.

| Evidence | Accepted at (UTC) |
| --- | --- |
| EID10383 | 2026-11-30 12:27:13 |
| EID10395 | 2026-11-30 12:12:49 |
| EID10654 | 2026-11-30 11:19:04 |
| EID11798 | 2026-11-30 14:37:06 |
| EID11803 | 2026-11-30 18:05:58 |
| EID11806 | 2026-12-01 13:17:35 |
| EID11807 | 2026-12-01 17:20:25 |
| EID13089 | 2026-11-30 01:49:35 |

Original December 2 nightly export hashes (SHA-256)

| Export | SHA-256 |
| --- | --- |
| [ClinicalEvidence](https://civicdb.org/downloads/nightly/nightly-ClinicalEvidenceSummaries.tsv) | `32ba850668947df70203fbdc84d9a64e260d2f909c1d2e63c15eb485b981fad9` |
| [MolecularProfile](https://civicdb.org/downloads/nightly/nightly-MolecularProfileSummaries.tsv) | `e86fe617e8c2103031eeaed1bd24cd273424940be2ea88c4ef74df51fce95765` |
| [Variant](https://civicdb.org/downloads/nightly/nightly-VariantSummaries.tsv) | `2467dc2d1c15eff1411dfa18ea06b71f1535728a7922e5818f054c8722b1bf13` |
