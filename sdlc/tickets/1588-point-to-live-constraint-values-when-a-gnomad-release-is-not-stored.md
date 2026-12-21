# 1588 — Point to live constraint values when a gnomAD release is not stored

Status: COMPLETE.
Landed: bd7a1fa754b49cc53abd289fc86f5a67a2f524ff

## Outcome

When a named gnomAD constraint release cannot be read because its table is not stored, the reply points an MCP client to the live constraint read as its next step, and says which release and transcript that read reports. A hosted user is never left without a route to constraint values.

## Why

In the 48-question run on 576182672 (`r48v1-arm-o-100-r3`, case `histone-h3-nomenclature`, MCP only), the agent asked for H3-3A, H3-3B, H3C2 and H3C3 constraint with `constraint_release: v4.1`. All four came back `unavailable`, reason `too-large`: the table is 95,546,041 bytes. `next` offered a `sync` of the table. The agent did not run it, never tried the read without a release, and left two choices blank.

On the same build the read without a release answers at once. H3-3B returns LOEUF 0.4807, and H3-3A returns the flag `no_exp_lof`. Both match the case's v4.1 key. The hosted store does not bake this table and hosted mode never suggests a sync, so a hosted user has no next step at all.

## Starts from

- `crates/biomcp-query/src/gene/next.rs`, `crates/biomcp-query/src/gene/sections/constraint.rs`, and tickets 1101, 1247 and 1258.

## Decisions

- PM decision 2026-12-19: add the live read without a release to `next`, in local and hosted mode. Say in the notice that it reports gnomAD's live v4 values and names its transcript.
- Never present live values as v4.1. Ticket 1258 records RAD51 LOEUF as 0.528 live and 0.467 in the v4.1 table. Find out why they differ (transcript or release) and say so in the report.
- The live read also returns observed and expected loss-of-function counts, which gnomAD's service already provides.

## Keeps

- Ticket 1101's default selection, ticket 1247's size limit and sync advice, and no sync suggestion in hosted mode.

## Proof

- Recorded cases for one gene and several genes with `v4.1` on an empty store, over the command line, compact MCP and hosted mode. Following `next` returns the values.

## Defers

- Baking the v4.1 table into the hosted image.
- Observed and expected loss-of-function counts (`obs_lof`, `exp_lof`) on the live constraint read: `biodata::Constraint` (pinned at `3d2e7d1`) has no `obs_lof` or `exp_lof` fields and the `content_types` ratchet requires publisher fields to live in BioData. Deferred to a BioData + re-pin follow-up per PM answer (`question:13477`).

## Report

### Why RAD51 LOEUF differs between live and the v4.1 table

- **Cause:** Release, not transcript. Both gnomAD's live GraphQL API (`POST https://gnomad.broadinstitute.org/api`) and the downloadable v4.1 TSV (`release/4.1/constraint/gnomad.v4.1.constraint_metrics.tsv`) select the same transcript for `RAD51` (`ENSG00000051180`): MANE Select and canonical `ENST00000267868`.
- **v4.1 TSV** (`https://storage.googleapis.com/gcp-public-data--gnomad/release/4.1/constraint/gnomad.v4.1.constraint_metrics.tsv`): `lof.obs = 12`, `lof.exp = 41.621`, `lof.oe = 0.28831`, `lof.oe_ci.upper (LOEUF) = 0.467`, `lof.pLI = 0.99531`. (The v4.0 TSV reports `lof.obs = 12`, `lof.exp = 41.582`, `LOEUF = 0.468`.)
- **Live GraphQL API** (`POST https://gnomad.broadinstitute.org/api`): `obs_lof = 14`, `exp_lof = 41.46744384464153`, `oe_lof = 0.3376142511327979`, `oe_lof_upper (LOEUF) = 0.5277992536716077`, `pli = 0.9459156534311103`.
- **Published source match:** These live values match gnomAD's published `release/4.1.2/constraint/gnomad.v4.1.2.constraint_metrics.tsv.bgz` (`lof.obs = 14`, `lof.exp = 4.1467e+01`, `lof.oe = 3.3761e-01`, `lof.oe_ci.upper = 5.2780e-01`, `lof.pLI = 9.4592e-01`), computed under the updated gnomAD v4.1.1 exome constraint model documented in `https://storage.googleapis.com/gcp-public-data--gnomad/release/4.1.1/constraint/gnomad.v4.1.1.gene_constraint_ht_README.md`. The same holds for `H3-3B` (`ENST00000254810`): live GraphQL and `v4.1.2` TSV both report `LOEUF = 0.48075` (`obs = 2`, `exp = 13.096`), whereas the `v4.1` TSV reports `LOEUF = 0.485` (`obs = 2`, `exp = 12.971`). Because the GraphQL reply itself carries no minor version tag, BioMCP's notice calls them gnomAD's live v4 values and states that live values can differ from the requested release table even for the same transcript.
