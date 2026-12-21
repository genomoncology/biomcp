# 1286 — drug-sources-nothing-and-scope

Status: COMPLETE.
Landed: 94d6d9a224cf0d25f38c1e9edf359e06423c87a3

Milestone: 10

Depends on: 1282

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: WHO Essential Medicines, MyChem.info, FAERS, FDA premarket approval.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

## Evidence

- WHO EML: `get drug osimertinib essential-medicines --source who-eml` is `failed` `bad-reply`; the source says "Rejected applications are not shown".
- MyChem.info: `get drug DB09330` is `failed` `bad-reply` on eight rows; DrugBank IDs are not accepted (deferred by ticket 1206): say there is no DrugBank-ID route instead of failing.
- FAERS: `search adverse-event tafasitamab --drug-role suspect` is `failed` `too-large` against BioMCP's own cap of 100: say the cap and how to narrow, never raise it.
- FDA premarket approval: `get diagnostic H140006 --source fda-pma` (a humanitarian device exemption). FDA data only through BioMCP; never fetch FDA sites.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.

## Starts from

- Starts from: the drug, adverse-event and diagnostic routes and their adapters.

## Keeps

- Keeps: Real outages still read `failed` with their reason.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{who_eml,mychem,faers,fda_pma}/`, drug, adverse-event and diagnostic cases.
