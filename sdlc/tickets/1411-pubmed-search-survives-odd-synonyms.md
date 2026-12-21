# 1411 — pubmed-search-survives-odd-synonyms

Status: COMPLETE.
Landed: 09cf2968c159f828247a5f360a855b6fb7223210

Milestone: 10

## Outcome

`search article --drug hydrocortisone --disease "adrenal insufficiency"` returns the same articles as `--drug Cortef` (about 4,668), not "complete, 0". Names carrying PubMed query syntax (at least `#`; check brackets, colons, asterisks and quotes too) are left out of or safely quoted in the term, and a PubMed reply that carries an error message with a zero count is `failed`, never `complete`. The same check is made for the other sources that take widened drug names in a query (ClinicalTrials.gov, openFDA, Europe PMC).

## Why

Finding B1 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: a source synonym "Hc #1" is read by PubMed as a reference to an earlier search, and the error is kept as a notice.

## Proof

- Proof: a case from saved replies for the hydrocortisone search that fails before the change, and a live run of both spellings agreeing.
- Correction (review, 2026-12-08, job j57820): the figure of about 4,668 is Cortef's, not hydrocortisone's. Cortef widens from its label to two names; hydrocortisone widens from ChEMBL to 30, including Cortisol. Live, hydrocortisone's term without both "Hc #" names counts 6,082, without "Hc #1" alone still 0 ("Wrong subquery #4"), and without the Hc names and Cortisol 4,794. So hydrocortisone's 6,082 holds Cortef's 4,668; making the two spellings widen to the same names is 1420.

## Starts from

- Starts from: `crates/biomcp-adapters/src/pubmed/query.rs:13`, `pubmed/mod.rs:159`, `pubmed/raw.rs:42`, and finding B1.

## Keeps

- Keeps: article search totals for names without odd characters, and honest notices for real PubMed warnings.

## Defers

- Defers: nothing.

## Changes

- Changes: the PubMed adapter, the shared place drug names are put into source queries, cases.
