# 1283 — variant-sources-nothing-and-scope

Status: COMPLETE.
Landed: 13134c76e136e5ff3d208d25e331c78ac0f2deb2

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: ClinVar, ClinGen Allele Registry, CIViC, Cancer Hotspots, gnomAD, cBioPortal, AlphaGenome, MyVariant.info.

From 1317: AlphaGenome answers SNVs it should score, or names the real cause when it cannot, instead of `bad-reply`.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

From 1317: Finding F25 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- ClinVar: `search variant --gene RNA5SP141 --source clinvar` and `get gene RNA5SP141 clinvar` are `failed` `bad-reply` / `partial` with a `--fresh` step; ClinVar's answer is count 0 with "phrase not found".
- `variant assertions rs113488022 --source clinvar` is `failed` while every source row is `ok`.
- Allele Registry: `get variant NP_000029.2:p.Ile1307Lys` is `failed`, source `ok`; it is a protein allele (ticket 1238 fixed `normalize` only).
- CIViC: `get variant 999999 civic` is `complete` with an empty section for an ID CIViC does not hold.
- Cancer Hotspots: `get variant NC_012920.1:m.12015T>C hotspots`; AlphaGenome: `get variant NC_012920.1:m.12015T>C alphagenome` (mitochondrial).
- gnomAD: `variant population 'NC_000017.11:g.43045700_43045800delinsA'`.
- cBioPortal: `variant recurrence 'NC_000023.10:g.76814303_76814306del' --source cbioportal --gene ATRX --study lgg_tcga_pan_can_atlas_2018 --profile lgg_tcga_pan_can_atlas_2018_mutations --sample-set lgg_tcga_pan_can_atlas_2018_all --build GRCh37`.
- MyVariant.info: `get variant clinvar:563563 all`.
- The three raw MyVariant queries in the search-shorthand case can legitimately return zero even when the structured protein search finds the variant. Show the source query/index and offer the structured form when the input supports it. This supplies the MyVariant empty-result witness for ticket 1311.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).
- (1317) AlphaGenome returned `bad-reply` for 3 of 5 SNVs tried with a key; cause not diagnosed. The key is in the job environment as `ALPHAGENOME_API_KEY`; never print it.
- Merged from 1317 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.
- Proof: (1317) The cause named with its request and reply (key redacted); an outside-in case on a recorded reply that fails on main.

## Starts from

- Starts from: the adapters under `crates/biomcp-adapters/src/` for each source and `crates/biomcp-query/src/variant/`. ClinVar files are at their 300-line limit: split first. Never raise a size, line or catalog limit to fit the fix; split code instead.; (1317) the AlphaGenome adapter.

## Keeps

- Keeps: Real outages still read `failed` with their reason.; (1317) Working SNV replies.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{clinvar,car,civic,hotspots,gnomad,cbioportal,alphagenome,myvariant}/`, variant cases.; (1317) `crates/biomcp-adapters/src/alphagenome/`, variant cases.
