# 1476 — Short drug names are judged per source, so formulas reach openFDA

Status: COMPLETE.
Landed: 7cf0c6167d379a3a4f76500b8aa76c44a63ddecf

## Outcome

A short drug name (two to four letters) is judged for the source it is sent to, not by PubMed alone. Chemical formulas such as KCl and NaCl, which name the salt in nearly every openFDA recall and label, are searched in openFDA, while PubMed still leaves out short names that mostly mean something else there (KCl is King's College London in 44% of its PubMed hits).

## Why

1473 (review accepted at e207bbfb6) made every short source name pass a PubMed "mostly names the drug" measurement before any source searches it. The 1473 reviewer found the measurement misjudges formulas, because authors write the formula without spelling out the name: in openFDA recalls, 14 of 16 KCl recalls and 81 of 85 NaCl recalls never spell out the name. Leaving KCl out cut the potassium chloride recall search from 70 to 56 recalls, a loss against main.

## Starts from

`crates/biomcp-query/src/drug/abbreviations.rs` and its caller `crates/biomcp-query/src/drug/name_fit.rs` (whose comment still says "abbreviation" and names 1465: update it). Options the reviewer named: measure short names per source (PubMed and openFDA separately), or send short names to PubMed only as title and abstract terms. Pick the simpler one that restores the openFDA recalls without reopening the 1465 article-search bug.

## Keeps

Every inclusion is measured; no unmeasured exception list. The PubMed article behaviour 1465 and 1473 fixed stays fixed. The honest reason wording from 1473 stays.

## Proof

A potassium chloride recall case that returns the 70 recalls main returns (fails on 1473's rule, passes on the branch), and the 1465 and 1473 article cases still pass.

## Findings (2026-12-11)

### Design: measure per source, not `[tiab]`

The ticket named two designs. Sending short names to PubMed as title and abstract terms was measured first and cannot restore the recalls: it keeps the co-mention count, and a formula is written without its name in abstracts too. PubMed E-utilities `esearch`, 2026-12-11:

| Query | Alone | With the drug | Share |
|---|---|---|---|
| `"KCl"[All Fields]` | 54,179 | 8,145 | 0.15 |
| `"KCl"[tiab]` | 30,084 | 8,126 | 0.27 |
| `"NaCl"[tiab]` | 84,735 | 23,041 | 0.27 |

Both stay under one half, so `[tiab]` would need an unmeasured exception to send them. It would also change the PubMed query builder and every recorded PubMed request holding a short name. Measuring in openFDA needs one more table and one argument, and leaves PubMed's requests as they are. That makes it the simpler of the two. The `[tiab]` counts are kept in the module comment of `crates/biomcp-query/src/drug/abbreviations.rs`.

Address noise is only part of the problem. `"KCl"[ad]` is 23,771 of KCl's 54,179 articles, mostly King's College London. `"NaCl"[ad]` is 6, yet NaCl is still only 0.27, because authors write the formula without naming the salt.

### Rule

- Each provider that resolves drug names now says where its short names were measured (`Corpus` in `abbreviations.rs`, passed beside the provider's `Fit` to `search_names::resolve` and `name_fit::capped`).
- Drug-source searches (openFDA label, Drugs@FDA, recall, EMA, FDA safety communications) and FAERS all go through `name_gather::gather`. They are judged by a short name's openFDA rows when it has any, and by its PubMed rows otherwise.
- Article, trial and pharmacogenomic searches are judged by PubMed rows alone, as before. No PubMed request changes, so the 1465 and 1473 article behaviour is untouched.
- The threshold (more than half), the rule that a row must be measured against a drug the record states, and the reasons are unchanged. A name with no row in either table is still left out as an unmeasured short name.

### openFDA rows (2026-12-11)

Each count uses the fields the search sends a name to: recalls `product_description`, `openfda.brand_name` and `openfda.generic_name`; labels `openfda.brand_name` and `openfda.generic_name`; Drugs@FDA `products.brand_name` and `products.active_ingredients.name`; FAERS `patient.drug.openfda.generic_name`, `patient.drug.openfda.brand_name` and `patient.drug.medicinalproduct`.

`both` counts the records in which the name stands for the drug. Recalls and labels were read one by one. A FAERS report counts when its harmonized generic name, medicinal product or active substance names the drug, which is a lower bound.

| Name | Drug | Recalls | Labels | Drugs@FDA | FAERS | Total | Share |
|---|---|---|---|---|---|---|---|
| KCl | potassium chloride | 16 of 16 (2 spell the name) | 0 | 0 | 4,114 of 5,788 | 4,130 of 5,804 | 0.71 |
| NaCl | sodium chloride | 85 of 85 (4 spell the name) | 2 of 2 | 0 | 77,346 of 78,073 | 77,433 of 78,160 | 0.99 |

- Each source that holds the name is over one half on its own.
- Neither name appears in EMA's medicines file (2,767 records) or in the FDA safety-communication seed.
- A label search reaches label text only when no name of its group names a label, and 312 labels name potassium chloride and 469 sodium chloride.
- Measured but not added: KI (potassium iodide). Its 2 labels are "Ki No Sin", a calcium carbonate product, and only 69 of its 47,490 FAERS reports name potassium iodide, so PubMed's row (left out) stands. HOAc is in no openFDA record.

### Tests

- Unit tests in `crates/biomcp-query/src/drug/abbreviations_tests.rs`:
  - KCl and NaCl are kept for openFDA and left out for PubMed.
  - A name without an openFDA row falls back to PubMed: ABC is left out and MTX kept.
  - The KCl row does not keep KCl for a record that never states potassium chloride.
  - Every row of both tables is checked.
- Saved-reply case `same-question/drug-recall-mineral-salt` was re-recorded live, expects 70 recalls and asserts "KCl" among the names searched.
- Recorded live on 2026-12-11 (blue:230): `search drug potassium chloride --source fda-drug-recall` is complete with 70 recalls. That matches the 70 that main returned before 1473 (2026-12-08). The recall request is byte-identical to the one main sent before 1473: its reply file name, the request's hash, is the one 1473 removed.
- Red, from the same job: with these replies and main's code at 87f4f3772, the case fails with replay-miss, because main leaves "KCl" out of the recall query.
- Also in the same job: fmt, clippy on the query crate, the `drug::` unit tests (31 passed) and the docs check passed.