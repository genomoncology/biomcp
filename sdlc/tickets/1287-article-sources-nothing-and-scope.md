# 1287 — article-sources-nothing-and-scope

Status: COMPLETE.
Landed: fa173d8b717d8f0a082cf6c4d5ee8762cc0f0f2b

Milestone: 10

Depends on: 1282
Depends on: 1270

## Outcome

Each of these sources' own "nothing" and "not this one" answers is mapped on purpose: an empty answer reads `complete` with zero or `absent`, an out-of-scope record reads as a scope refusal that names the scope, on every route to the source, and none offers a retry that cannot succeed. Sources: Semantic Scholar, PubTator, PMC Open Access.

From 1277: `article citations <PMID>` reads iCite's null citing list as an empty list (`complete`, 0) and a PMID iCite does not hold as `absent`, never `failed` `bad-reply` with a `--fresh` step.

From 1289: `search article --gene G --variant V --source pubmed,litvar` returns PubMed's rows beside LitVar's candidates; a step BioMCP offers never drops a source the caller already had results from.

## Why

Finding F18 (and the matching rubric grades for steps 3, 4 and 6) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md): the source said "nothing" or "not this one", and BioMCP says it failed.

From 1277: Finding F12 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md): an uncited paper fails, and the article card offers that call.

From 1289: Finding F13 (second part) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- Semantic Scholar: `article references 10.1038/nature05933 --source semantic-scholar` is `failed` `unavailable`; the publisher elided the references. `article pdf 10.64898/2026.01.22.701073 --save x.pdf` disagrees with `get article 10.64898/2026.01.22.701073`.
- PubTator: `search article --source pubtator --gene NOTAGENEXYZ`; `get article 43102389 --section annotations`.
- PMC Open Access: `article text 38376333`; `article text 40073356` against `get article 40073356 --section fulltext` disagree.
- Depends on ticket 1282 for the no-retry rule; this ticket maps the reasons. A scope fix covers every route to the source (design step 10).
- (1277) `biomcp article citations 30010954`: `failed`, `bad-reply`, exit 4, a `--fresh` step; `get article 30010954 --section citations` shows `cited_by: 0`, `complete`, and offers `article citations 30010954` (j50379).
- (1277) iCite writes a null citing list for an uncited paper; 35 of 175 sampled PMIDs it holds were uncited.
- (1289) `search article --gene EGFR --variant c.2235_2249del` returns PubMed's 6 papers and offers `--source pubmed,litvar`; that step returns `partial`, 0 items and three LitVar candidates, with no PubMed row (j50379). Smallest fix: run the other requested sources beside the LitVar candidates.
- Merged from 1277, 1289 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: Outside-in cases on recorded replies, one per witness above, each showing the mapped outcome; each fails on main.
- Proof: (1277) Outside-in cases on recorded replies: an uncited PMID returns `complete`, 0; a PMID iCite lacks returns `absent`.
- Proof: (1289) Outside-in case on recorded replies that follows the offered step and gets PubMed's rows plus the LitVar candidates.

## Starts from

- Starts from: the article routes in `crates/biomcp-query/src/article/` and their adapters.; (1277) The iCite adapter (`crates/biomcp-adapters/src/icite/`).; (1289) the article search fan-out in `crates/biomcp-query/src/article/`.

## Keeps

- Keeps: Real outages still read `failed` with their reason.; (1277) Cited papers.; (1289) LitVar candidate handling.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/{semantic_scholar,pubtator,pmc_oa}/`, article cases.; (1277) `crates/biomcp-adapters/src/icite/`, article cases.; (1289) `crates/biomcp-query/src/article/`, article cases.
