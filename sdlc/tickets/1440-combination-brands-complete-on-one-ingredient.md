# 1440 — combination-brands-complete-on-one-ingredient

Status: COMPLETE.
Landed: 4c90462ba45a13e2dfe7e730644cc56d2b2c53df

## Outcome

Two combination brands the 1433 review found still answering wrongly are right: `get drug Neosporin` is `partial` and names its ingredients (neomycin, polymyxin B and bacitracin) instead of `complete` on neomycin sulfate, and `get drug Prepopik` (sodium picosulfate, magnesium oxide and citric acid) is not `complete` with no record name. No brand in the probe list is `complete` on a single ingredient of a combination or `complete` without naming a record.

## Why

Found by the reviewer's 133-name live probe for ticket 1433; both behave the same before and after 1433, so their causes are elsewhere in the resolver. A reply that is complete for the wrong thing is a proxy bug (Ian, 2026-12-08).

## Starts from

- Starts from: the single drug-name resolver under `crates/biomcp-query/src/drug/resolve/` (`combination.rs` after 1433), its design record `sdlc/records/1420/resolver-design.md`, and the probe table `sdlc/records/1420/1433-combination-probe.md`. First reproduce both names through a job and find the cause of each: they may differ (a salt form read as the whole product; a product whose ingredients are not drug records).

## Keeps

- Keeps: every row of the 1433 probe table keeps its status and names, except rows this ticket fixes; one resolver, no second path, no new request; the same question gives the same answer.

PM decision, 2026-12-09: when a product's ingredient is not a drug record in any source the resolver reads, the reply names the ingredients the source states and is `partial`; it never reports `complete` for a product it could not fully resolve.

## Proof

- Proof: saved-reply cases for Neosporin and Prepopik failing on main; the 1433 probe list rerun through a job with the table updated in place; if the review's comma-less mineral-salt order case ("famotidine calcium carbonate magnesium hydroxide" naming two of three) can be reproduced from a real source row, a unit case for it, otherwise one line saying no source row shows it; the landing gate.

Depends on: 1433

## Proof record

- Reproduced through a job on main (pm job j60157): Neosporin `complete` on neomycin sulfate (UNII 057Y626693) with a notice that ChEMBL record CHEMBL3989769 supplied the name; Prepopik `complete` on MyChem record 1304095 with no name. The causes differ; see `sdlc/records/1420/resolver-design.md`, "1440".
- Case `tests/cases/drug/brands-without-a-whole-product-record.yaml`, recorded live on the branch (relay job 60).
- Probe of 222 names on main and the branch (relay jobs 59 and 60): only Neosporin and Prepopik changed; table updated in place in `sdlc/records/1420/1433-combination-probe.md`.
- Mineral-salt order case: no source row shows it (every MyChem row of famotidine, calcium carbonate and magnesium hydroxide uses commas), so no unit case.